use std::sync::Arc;
use std::collections::VecDeque;
use tokio::sync::Mutex;
use tracing::debug;

/// Connection pool for upstream connections
pub struct ConnectionPool<T> {
    connections: Arc<Mutex<VecDeque<T>>>,
    max_size: usize,
    max_idle: usize,
}

impl<T> ConnectionPool<T> {
    /// Create a new connection pool
    pub fn new(max_size: usize, max_idle: usize) -> Self {
        Self {
            connections: Arc::new(Mutex::new(VecDeque::new())),
            max_size,
            max_idle,
        }
    }

    /// Get a connection from the pool
    pub async fn get(&self) -> Option<T> {
        let mut pool = self.connections.lock().await;
        pool.pop_front()
    }

    /// Return a connection to the pool
    pub async fn return_connection(&self, conn: T) {
        let mut pool = self.connections.lock().await;
        if pool.len() < self.max_idle {
            pool.push_back(conn);
            debug!("Connection returned to pool");
        } else {
            debug!("Connection pool full, dropping connection");
        }
    }

    /// Get current pool size
    pub async fn size(&self) -> usize {
        let pool = self.connections.lock().await;
        pool.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection_pool_creation() {
        let pool: ConnectionPool<String> = ConnectionPool::new(10, 5);
        assert_eq!(pool.size().await, 0);
    }
}
