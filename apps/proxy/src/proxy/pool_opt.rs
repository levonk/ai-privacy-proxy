use anyhow::Result;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tracing::{debug, info, warn};

/// Connection pool configuration
#[derive(Debug, Clone)]
pub struct PoolConfig {
    /// Maximum number of connections
    pub max_connections: usize,
    
    /// Minimum number of connections to maintain
    pub min_connections: usize,
    
    /// Connection timeout
    pub connection_timeout_ms: u64,
    
    /// Idle timeout for connections
    pub idle_timeout_ms: u64,
    
    /// Maximum lifetime of a connection
    pub max_lifetime_ms: u64,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_connections: 10,
            min_connections: 2,
            connection_timeout_ms: 5000,
            idle_timeout_ms: 60000,
            max_lifetime_ms: 300000, // 5 minutes
        }
    }
}

/// Connection pool entry
struct PoolEntry {
    /// Connection creation time
    created_at: Instant,
    
    /// Last used time
    last_used: Instant,
    
    /// Whether the connection is in use
    in_use: bool,
}

impl PoolEntry {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            created_at: now,
            last_used: now,
            in_use: false,
        }
    }

    fn age(&self) -> Duration {
        self.created_at.elapsed()
    }

    fn idle_time(&self) -> Duration {
        self.last_used.elapsed()
    }

    fn is_expired(&self, config: &PoolConfig) -> bool {
        self.age() > Duration::from_millis(config.max_lifetime_ms)
            || self.idle_time() > Duration::from_millis(config.idle_timeout_ms)
    }
}

/// Optimized connection pool
pub struct ConnectionPool {
    config: PoolConfig,
    semaphore: Arc<Semaphore>,
    entries: Arc<tokio::sync::RwLock<Vec<PoolEntry>>>,
}

impl ConnectionPool {
    /// Create a new connection pool
    pub fn new(config: PoolConfig) -> Self {
        info!("Creating connection pool with max_connections={}", config.max_connections);
        Self {
            semaphore: Arc::new(Semaphore::new(config.max_connections)),
            config,
            entries: Arc::new(tokio::sync::RwLock::new(Vec::new())),
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(PoolConfig::default())
    }

    /// Acquire a connection from the pool
    pub async fn acquire(&self) -> Result<()> {
        let _permit = tokio::time::timeout(
            Duration::from_millis(self.config.connection_timeout_ms),
            self.semaphore.acquire()
        )
        .await
        .map_err(|_| anyhow::anyhow!("Connection acquisition timed out"))?;

        // Mark an entry as in use
        let mut entries = self.entries.write().await;
        for entry in entries.iter_mut() {
            if !entry.in_use {
                entry.in_use = true;
                entry.last_used = Instant::now();
                debug!("Acquired connection from pool");
                return Ok(());
            }
        }

        // No available entry, create a new one
        entries.push(PoolEntry::new());
        debug!("Created new connection");
        Ok(())
    }

    /// Release a connection back to the pool
    pub async fn release(&self) {
        let mut entries = self.entries.write().await;
        for entry in entries.iter_mut() {
            if entry.in_use {
                entry.in_use = false;
                entry.last_used = Instant::now();
                debug!("Released connection to pool");
                break;
            }
        }

        // Clean up expired entries
        self.cleanup_expired(&mut entries).await;

        // Ensure minimum connections
        self.ensure_minimum(&mut entries).await;

        self.semaphore.add_permits(1);
    }

    /// Clean up expired connections
    async fn cleanup_expired(&self, entries: &mut Vec<PoolEntry>) {
        let before = entries.len();
        entries.retain(|e| !e.is_expired(&self.config) || e.in_use);
        let after = entries.len();
        
        if before != after {
            debug!("Cleaned up {} expired connections", before - after);
        }
    }

    /// Ensure minimum number of connections
    async fn ensure_minimum(&self, entries: &mut Vec<PoolEntry>) {
        let current = entries.len();
        let min = self.config.min_connections;
        
        if current < min {
            let to_add = min - current;
            for _ in 0..to_add {
                entries.push(PoolEntry::new());
            }
            debug!("Added {} connections to meet minimum", to_add);
        }
    }

    /// Get pool statistics
    pub async fn stats(&self) -> PoolStats {
        let entries = self.entries.read().await;
        let total = entries.len();
        let in_use = entries.iter().filter(|e| e.in_use).count();
        let idle = total - in_use;

        PoolStats {
            total_connections: total,
            active_connections: in_use,
            idle_connections: idle,
            max_connections: self.config.max_connections,
        }
    }

    /// Get the configuration
    pub fn config(&self) -> &PoolConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: PoolConfig) {
        self.config = config;
    }
}

impl Default for ConnectionPool {
    fn default() -> Self {
        Self::with_default_config()
    }
}

/// Pool statistics
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub total_connections: usize,
    pub active_connections: usize,
    pub idle_connections: usize,
    pub max_connections: usize,
}

impl PoolStats {
    /// Calculate pool utilization
    pub fn utilization(&self) -> f64 {
        if self.max_connections == 0 {
            return 0.0;
        }
        (self.active_connections as f64 / self.max_connections as f64) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_pool_creation() {
        let pool = ConnectionPool::with_default_config();
        assert_eq!(pool.config.max_connections, 10);
    }

    #[tokio::test]
    async fn test_acquire_release() {
        let pool = ConnectionPool::with_default_config();
        pool.acquire().await.unwrap();
        pool.release().await;
    }

    #[tokio::test]
    async fn test_pool_stats() {
        let pool = ConnectionPool::with_default_config();
        pool.acquire().await.unwrap();
        
        let stats = pool.stats().await;
        assert!(stats.active_connections > 0);
        
        pool.release().await;
    }

    #[test]
    fn test_pool_config_default() {
        let config = PoolConfig::default();
        assert_eq!(config.max_connections, 10);
        assert_eq!(config.min_connections, 2);
    }

    #[test]
    fn test_pool_stats_utilization() {
        let stats = PoolStats {
            total_connections: 10,
            active_connections: 5,
            idle_connections: 5,
            max_connections: 10,
        };
        
        assert!((stats.utilization() - 50.0).abs() < 0.1);
    }
}
