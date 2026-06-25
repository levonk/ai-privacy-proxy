use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// Memory usage tracker
#[derive(Debug, Clone)]
pub struct MemoryTracker {
    /// Current memory usage in bytes
    current_usage: Arc<AtomicU64>,
    
    /// Peak memory usage in bytes
    peak_usage: Arc<AtomicU64>,
    
    /// Memory limit in bytes
    limit: u64,
}

impl MemoryTracker {
    /// Create a new memory tracker
    pub fn new(limit: u64) -> Self {
        info!("Creating memory tracker with limit: {} MB", limit / 1024 / 1024);
        Self {
            current_usage: Arc::new(AtomicU64::new(0)),
            peak_usage: Arc::new(AtomicU64::new(0)),
            limit,
        }
    }

    /// Create with default limit (2GB)
    pub fn with_default_limit() -> Self {
        Self::new(2 * 1024 * 1024 * 1024) // 2GB
    }

    /// Record memory allocation
    pub fn allocate(&self, bytes: u64) {
        let current = self.current_usage.fetch_add(bytes, Ordering::SeqCst) + bytes;
        
        // Update peak if necessary
        let mut peak = self.peak_usage.load(Ordering::SeqCst);
        while current > peak {
            match self.peak_usage.compare_exchange_weak(peak, current, Ordering::SeqCst, Ordering::Relaxed) {
                Ok(_) => break,
                Err(new_peak) => peak = new_peak,
            }
        }

        debug!("Allocated {} bytes, current usage: {} MB", bytes, current / 1024 / 1024);

        if current > self.limit {
            warn!("Memory usage exceeded limit: {} MB > {} MB", 
                  current / 1024 / 1024, self.limit / 1024 / 1024);
        }
    }

    /// Record memory deallocation
    pub fn deallocate(&self, bytes: u64) {
        let current = self.current_usage.fetch_sub(bytes, Ordering::SeqCst) - bytes;
        debug!("Deallocated {} bytes, current usage: {} MB", bytes, current / 1024 / 1024);
    }

    /// Get current memory usage
    pub fn current_usage(&self) -> u64 {
        self.current_usage.load(Ordering::SeqCst)
    }

    /// Get peak memory usage
    pub fn peak_usage(&self) -> u64 {
        self.peak_usage.load(Ordering::SeqCst)
    }

    /// Get memory limit
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// Check if memory limit is exceeded
    pub fn is_over_limit(&self) -> bool {
        self.current_usage() > self.limit
    }

    /// Get memory usage as percentage of limit
    pub fn usage_percentage(&self) -> f64 {
        if self.limit == 0 {
            return 0.0;
        }
        (self.current_usage() as f64 / self.limit as f64) * 100.0
    }

    /// Reset the tracker
    pub fn reset(&self) {
        self.current_usage.store(0, Ordering::SeqCst);
        self.peak_usage.store(0, Ordering::SeqCst);
        info!("Memory tracker reset");
    }
}

impl Default for MemoryTracker {
    fn default() -> Self {
        Self::with_default_limit()
    }
}

/// Memory pool for reusing allocations
pub struct MemoryPool<T> {
    pool: Vec<T>,
    max_size: usize,
}

impl<T> MemoryPool<T> {
    /// Create a new memory pool
    pub fn new(max_size: usize) -> Self {
        Self {
            pool: Vec::with_capacity(max_size),
            max_size,
        }
    }

    /// Get an item from the pool or create a new one
    pub fn get_or_create<F>(&mut self, creator: F) -> T
    where
        F: FnOnce() -> T,
    {
        if let Some(item) = self.pool.pop() {
            debug!("Reusing item from pool");
            item
        } else {
            debug!("Creating new item");
            creator()
        }
    }

    /// Return an item to the pool
    pub fn return_item(&mut self, item: T) {
        if self.pool.len() < self.max_size {
            self.pool.push(item);
            debug!("Returned item to pool, pool size: {}", self.pool.len());
        } else {
            debug!("Pool full, item dropped");
        }
    }

    /// Get the current pool size
    pub fn size(&self) -> usize {
        self.pool.len()
    }

    /// Clear the pool
    pub fn clear(&mut self) {
        self.pool.clear();
        debug!("Memory pool cleared");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_tracker_creation() {
        let tracker = MemoryTracker::with_default_limit();
        assert_eq!(tracker.limit(), 2 * 1024 * 1024 * 1024);
    }

    #[test]
    fn test_memory_allocation() {
        let tracker = MemoryTracker::new(1024);
        tracker.allocate(512);
        assert_eq!(tracker.current_usage(), 512);
    }

    #[test]
    fn test_memory_deallocation() {
        let tracker = MemoryTracker::new(1024);
        tracker.allocate(512);
        tracker.deallocate(256);
        assert_eq!(tracker.current_usage(), 256);
    }

    #[test]
    fn test_peak_usage() {
        let tracker = MemoryTracker::new(1024);
        tracker.allocate(512);
        tracker.allocate(256);
        tracker.deallocate(256);
        assert_eq!(tracker.peak_usage(), 768);
    }

    #[test]
    fn test_is_over_limit() {
        let tracker = MemoryTracker::new(1024);
        tracker.allocate(2048);
        assert!(tracker.is_over_limit());
    }

    #[test]
    fn test_usage_percentage() {
        let tracker = MemoryTracker::new(1024);
        tracker.allocate(512);
        assert!((tracker.usage_percentage() - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_memory_pool() {
        let mut pool: MemoryPool<String> = MemoryPool::new(5);
        
        let item1 = pool.get_or_create(|| "item1".to_string());
        pool.return_item(item1);
        
        let item2 = pool.get_or_create(|| "item2".to_string());
        assert_eq!(item2, "item1"); // Should reuse
    }

    #[test]
    fn test_memory_pool_max_size() {
        let mut pool: MemoryPool<String> = MemoryPool::new(2);
        
        pool.return_item("item1".to_string());
        pool.return_item("item2".to_string());
        pool.return_item("item3".to_string()); // Should be dropped
        
        assert_eq!(pool.size(), 2);
    }
}
