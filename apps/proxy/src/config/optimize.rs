use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// Configuration cache entry
struct ConfigCacheEntry {
    /// Cached configuration data
    data: String,
    
    /// When this entry was loaded
    loaded_at: Instant,
    
    /// When this entry was last accessed
    last_accessed: Instant,
    
    /// File modification time at load time
    file_mtime: Option<std::time::SystemTime>,
}

impl ConfigCacheEntry {
    fn new(data: String, file_mtime: Option<std::time::SystemTime>) -> Self {
        let now = Instant::now();
        Self {
            data,
            loaded_at: now,
            last_accessed: now,
            file_mtime,
        }
    }

    fn record_access(&mut self) {
        self.last_accessed = Instant::now();
    }

    fn is_stale(&self, ttl: Duration) -> bool {
        self.loaded_at.elapsed() > ttl
    }

    fn has_file_changed(&self) -> bool {
        if let Some(mtime) = self.file_mtime {
            if let Ok(current_mtime) = std::fs::metadata("dummy").map(|m| m.modified()) {
                // In a real implementation, we would check the actual file
                // For now, we'll skip this check
                return false;
            }
        }
        false
    }
}

/// Optimized configuration loader with caching
pub struct OptimizedConfigLoader {
    /// Cache for configuration files
    cache: Arc<RwLock<HashMap<PathBuf, ConfigCacheEntry>>>,
    
    /// Time-to-live for cache entries
    ttl: Duration,
    
    /// Whether to enable caching
    enable_cache: bool,
}

impl OptimizedConfigLoader {
    /// Create a new optimized config loader
    pub fn new(ttl: Duration, enable_cache: bool) -> Self {
        info!("Creating optimized config loader with ttl={:?}, cache={}", ttl, enable_cache);
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            ttl,
            enable_cache,
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(Duration::from_secs(300), true) // 5 minutes TTL
    }

    /// Load a configuration file with caching
    pub async fn load_config(&self, path: &PathBuf) -> Result<String> {
        if !self.enable_cache {
            return self.load_config_uncached(path).await;
        }

        // Check cache first
        {
            let cache = self.cache.read().unwrap();
            if let Some(entry) = cache.get(path) {
                if !entry.is_stale(self.ttl) && !entry.has_file_changed() {
                    entry.record_access();
                    debug!("Cache hit for config: {:?}", path);
                    return Ok(entry.data.clone());
                }
            }
        }

        // Cache miss or stale - load from file
        debug!("Cache miss for config: {:?}", path);
        let data = self.load_config_uncached(path).await?;

        // Get file modification time
        let file_mtime = std::fs::metadata(path)
            .ok()
            .and_then(|m| m.modified().ok());

        // Cache the result
        let entry = ConfigCacheEntry::new(data.clone(), file_mtime);
        let mut cache = self.cache.write().unwrap();
        cache.insert(path.clone(), entry);

        Ok(data)
    }

    /// Load configuration without caching
    async fn load_config_uncached(&self, path: &PathBuf) -> Result<String> {
        let start = Instant::now();
        let data = tokio::fs::read_to_string(path)
            .await
            .context("Failed to read config file")?;
        
        debug!("Loaded config from file in {:?}", start.elapsed());
        Ok(data)
    }

    /// Reload a configuration file
    pub async fn reload_config(&self, path: &PathBuf) -> Result<String> {
        debug!("Force reloading config: {:?}", path);
        
        // Remove from cache
        let mut cache = self.cache.write().unwrap();
        cache.remove(path);
        
        // Load fresh
        self.load_config(path).await
    }

    /// Clear the cache
    pub fn clear_cache(&self) {
        let mut cache = self.cache.write().unwrap();
        let count = cache.len();
        cache.clear();
        info!("Cleared config cache ({} entries)", count);
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> CacheStats {
        let cache = self.cache.read().unwrap();
        let total = cache.len();
        let stale = cache.values().filter(|e| e.is_stale(self.ttl)).count();
        
        CacheStats {
            total_entries: total,
            valid_entries: total - stale,
            stale_entries: stale,
        }
    }

    /// Get the configuration
    pub fn config(&self) -> (Duration, bool) {
        (self.ttl, self.enable_cache)
    }

    /// Update the configuration
    pub fn set_config(&mut self, ttl: Duration, enable_cache: bool) {
        self.ttl = ttl;
        self.enable_cache = enable_cache;
    }
}

impl Default for OptimizedConfigLoader {
    fn default() -> Self {
        Self::with_default_config()
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_entries: usize,
    pub valid_entries: usize,
    pub stale_entries: usize,
}

impl CacheStats {
    /// Calculate cache hit rate (would need hit/miss counters in real implementation)
    pub fn hit_rate(&self) -> f64 {
        // Placeholder - would need actual hit/miss tracking
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_optimized_config_loader_creation() {
        let loader = OptimizedConfigLoader::with_default_config();
        let (ttl, cache) = loader.config();
        assert_eq!(ttl, Duration::from_secs(300));
        assert!(cache);
    }

    #[tokio::test]
    async fn test_load_config_uncached() {
        let loader = OptimizedConfigLoader::new(Duration::from_secs(60), false);
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        std::fs::write(&config_path, "test_config = true").unwrap();
        
        let result = loader.load_config(&config_path).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "test_config = true");
    }

    #[tokio::test]
    async fn test_load_config_cached() {
        let loader = OptimizedConfigLoader::with_default_config();
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        std::fs::write(&config_path, "test_config = true").unwrap();
        
        // First load
        let result1 = loader.load_config(&config_path).await.unwrap();
        assert_eq!(result1, "test_config = true");
        
        // Second load (should be cached)
        let result2 = loader.load_config(&config_path).await.unwrap();
        assert_eq!(result2, "test_config = true");
    }

    #[tokio::test]
    async fn test_reload_config() {
        let loader = OptimizedConfigLoader::with_default_config();
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        std::fs::write(&config_path, "test_config = true").unwrap();
        
        let result1 = loader.load_config(&config_path).await.unwrap();
        assert_eq!(result1, "test_config = true");
        
        // Modify file
        std::fs::write(&config_path, "test_config = false").unwrap();
        
        // Reload
        let result2 = loader.reload_config(&config_path).await.unwrap();
        assert_eq!(result2, "test_config = false");
    }

    #[tokio::test]
    async fn test_clear_cache() {
        let loader = OptimizedConfigLoader::with_default_config();
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");
        
        std::fs::write(&config_path, "test_config = true").unwrap();
        
        loader.load_config(&config_path).await.unwrap();
        loader.clear_cache();
        
        let stats = loader.cache_stats();
        assert_eq!(stats.total_entries, 0);
    }

    #[test]
    fn test_cache_stats() {
        let stats = CacheStats {
            total_entries: 10,
            valid_entries: 8,
            stale_entries: 2,
        };
        assert_eq!(stats.total_entries, 10);
        assert_eq!(stats.valid_entries, 8);
    }
}
