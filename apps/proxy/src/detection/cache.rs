use crate::detection::result::DetectionResult;
use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// Simple in-memory cache for detection results
pub struct DetectionCache<K>
where
    K: Hash + Eq + Clone,
{
    entries: HashMap<K, CacheEntry>,
    ttl: Duration,
    max_size: usize,
}

impl<K> DetectionCache<K>
where
    K: Hash + Eq + Clone,
{
    /// Create a new detection cache
    pub fn new(ttl: Duration, max_size: usize) -> Self {
        Self {
            entries: HashMap::new(),
            ttl,
            max_size,
        }
    }

    /// Get a cached result if it exists and is not expired
    pub fn get(&self, key: &K) -> Option<&DetectionResult> {
        if let Some(entry) = self.entries.get(key) {
            if entry.is_valid() {
                return Some(&entry.result);
            }
        }
        None
    }

    /// Insert a result into the cache
    pub fn insert(&mut self, key: K, result: DetectionResult) {
        // Remove expired entries if cache is full
        if self.entries.len() >= self.max_size {
            self.cleanup_expired();
        }
        
        // If still full, remove oldest entry
        if self.entries.len() >= self.max_size {
            self.remove_oldest();
        }
        
        let entry = CacheEntry::new(result, self.ttl);
        self.entries.insert(key, entry);
    }

    /// Remove a specific entry from the cache
    pub fn remove(&mut self, key: &K) {
        self.entries.remove(key);
    }

    /// Clear all entries from the cache
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get the number of entries in the cache
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Clean up expired entries
    fn cleanup_expired(&mut self) {
        self.entries.retain(|_, entry| entry.is_valid());
    }

    /// Remove the oldest entry
    fn remove_oldest(&mut self) {
        if let Some(oldest_key) = self.entries
            .iter()
            .min_by_key(|(_, entry)| entry.created_at)
            .map(|(key, _)| key.clone())
        {
            self.entries.remove(&oldest_key);
        }
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        let valid_entries = self.entries.values().filter(|e| e.is_valid()).count();
        CacheStats {
            total_entries: self.entries.len(),
            valid_entries,
            expired_entries: self.entries.len() - valid_entries,
            max_size: self.max_size,
        }
    }
}

impl<K> Default for DetectionCache<K>
where
    K: Hash + Eq + Clone,
{
    fn default() -> Self {
        Self::new(Duration::from_secs(300), 1000) // 5 minutes TTL, 1000 max entries
    }
}

/// Cache entry with expiration
struct CacheEntry {
    result: DetectionResult,
    created_at: Instant,
    ttl: Duration,
}

impl CacheEntry {
    fn new(result: DetectionResult, ttl: Duration) -> Self {
        Self {
            result,
            created_at: Instant::now(),
            ttl,
        }
    }

    fn is_valid(&self) -> bool {
        self.created_at.elapsed() < self.ttl
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_entries: usize,
    pub valid_entries: usize,
    pub expired_entries: usize,
    pub max_size: usize,
}

impl CacheStats {
    pub fn usage_percentage(&self) -> f64 {
        if self.max_size == 0 {
            return 0.0;
        }
        (self.total_entries as f64 / self.max_size as f64) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::result::DetectionMetadata;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_cache_insert_and_get() {
        let mut cache = DetectionCache::<String>::new(Duration::from_secs(60), 10);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result);
        
        assert_eq!(cache.len(), 1);
        assert!(cache.get(&"key1".to_string()).is_some());
    }

    #[test]
    fn test_cache_expiration() {
        let mut cache = DetectionCache::<String>::new(Duration::from_millis(100), 10);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result);
        
        thread::sleep(Duration::from_millis(150));
        
        assert!(cache.get(&"key1".to_string()).is_none());
    }

    #[test]
    fn test_cache_max_size() {
        let mut cache = DetectionCache::<String>::new(Duration::from_secs(60), 2);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result.clone());
        cache.insert("key2".to_string(), result.clone());
        cache.insert("key3".to_string(), result);
        
        assert!(cache.len() <= 2);
    }

    #[test]
    fn test_cache_remove() {
        let mut cache = DetectionCache::<String>::new(Duration::from_secs(60), 10);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result);
        
        cache.remove(&"key1".to_string());
        
        assert_eq!(cache.len(), 0);
        assert!(cache.get(&"key1".to_string()).is_none());
    }

    #[test]
    fn test_cache_clear() {
        let mut cache = DetectionCache::<String>::new(Duration::from_secs(60), 10);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result.clone());
        cache.insert("key2".to_string(), result);
        
        cache.clear();
        
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_cache_stats() {
        let mut cache = DetectionCache::<String>::new(Duration::from_secs(60), 10);
        
        let result = DetectionResult::new(vec![], DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(10)));
        cache.insert("key1".to_string(), result);
        
        let stats = cache.stats();
        assert_eq!(stats.total_entries, 1);
        assert_eq!(stats.valid_entries, 1);
        assert_eq!(stats.expired_entries, 0);
    }
}
