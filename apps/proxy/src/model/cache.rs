use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

use crate::model::inference::ModelInference;

/// Cache entry for a loaded model
#[derive(Clone)]
struct CacheEntry {
    /// The cached model inference instance
    model: Arc<ModelInference>,
    
    /// When this entry was created
    created_at: Instant,
    
    /// When this entry was last accessed
    last_accessed: Instant,
    
    /// Number of times this entry has been accessed
    access_count: u64,
}

impl CacheEntry {
    fn new(model: Arc<ModelInference>) -> Self {
        let now = Instant::now();
        Self {
            model,
            created_at: now,
            last_accessed: now,
            access_count: 0,
        }
    }
    
    fn record_access(&mut self) {
        self.last_accessed = Instant::now();
        self.access_count += 1;
    }
    
    fn age(&self) -> Duration {
        self.created_at.elapsed()
    }
    
    fn time_since_last_access(&self) -> Duration {
        self.last_accessed.elapsed()
    }
}

/// Model cache configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Maximum number of models to cache
    pub max_entries: usize,
    
    /// Maximum age of a cache entry before eviction
    pub max_age: Duration,
    
    /// Maximum time since last access before eviction
    pub max_idle_time: Duration,
    
    /// Whether to enable cache statistics
    pub enable_stats: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 4,
            max_age: Duration::from_secs(3600), // 1 hour
            max_idle_time: Duration::from_secs(1800), // 30 minutes
            enable_stats: true,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    /// Total number of cache hits
    pub hits: u64,
    
    /// Total number of cache misses
    pub misses: u64,
    
    /// Number of evictions
    pub evictions: u64,
    
    /// Current number of entries
    pub current_entries: usize,
}

impl CacheStats {
    /// Calculate cache hit rate
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            return 0.0;
        }
        (self.hits as f64 / total as f64) * 100.0
    }
}

/// Model cache for caching loaded models
pub struct ModelCache {
    /// Cache entries keyed by model path
    entries: RwLock<HashMap<PathBuf, CacheEntry>>,
    
    /// Cache configuration
    config: CacheConfig,
    
    /// Cache statistics
    stats: RwLock<CacheStats>,
}

impl ModelCache {
    /// Create a new model cache with default configuration
    pub fn new() -> Self {
        Self::with_config(CacheConfig::default())
    }
    
    /// Create a new model cache with custom configuration
    pub fn with_config(config: CacheConfig) -> Self {
        info!("Creating model cache with max_entries={}, max_age={:?}", 
              config.max_entries, config.max_age);
        Self {
            entries: RwLock::new(HashMap::new()),
            config,
            stats: RwLock::new(CacheStats::default()),
        }
    }
    
    /// Get a model from cache, loading it if not present
    pub fn get_or_load<F>(&self, model_path: PathBuf, loader: F) -> Result<Arc<ModelInference>>
    where
        F: FnOnce() -> Result<ModelInference>,
    {
        // Try to get from cache first
        if let Some(model) = self.get(&model_path) {
            return Ok(model);
        }
        
        // Cache miss - load the model
        debug!("Cache miss for model: {:?}", model_path);
        self.record_miss();
        
        let model = loader()
            .map_err(|e| anyhow::anyhow!("Failed to load model for caching: {}", e))?;
        
        let model_arc = Arc::new(model);
        
        // Add to cache
        self.insert(model_path.clone(), model_arc.clone())?;
        
        Ok(model_arc)
    }
    
    /// Get a model from cache if present
    pub fn get(&self, model_path: &PathBuf) -> Option<Arc<ModelInference>> {
        let mut entries = self.entries.write().ok()?;
        
        if let Some(entry) = entries.get_mut(model_path) {
            entry.record_access();
            self.record_hit();
            debug!("Cache hit for model: {:?}", model_path);
            Some(entry.model.clone())
        } else {
            None
        }
    }
    
    /// Insert a model into the cache
    pub fn insert(&self, model_path: PathBuf, model: Arc<ModelInference>) -> Result<()> {
        let mut entries = self.entries.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on cache: {}", e))?;
        
        // Check if we need to evict entries
        if entries.len() >= self.config.max_entries {
            self.evict_entries(&mut entries)?;
        }
        
        let entry = CacheEntry::new(model);
        entries.insert(model_path, entry);
        
        // Update stats
        let mut stats = self.stats.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on stats: {}", e))?;
        stats.current_entries = entries.len();
        
        debug!("Inserted model into cache, current entries: {}", entries.len());
        Ok(())
    }
    
    /// Remove a model from the cache
    pub fn remove(&self, model_path: &PathBuf) -> Result<bool> {
        let mut entries = self.entries.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on cache: {}", e))?;
        
        let removed = entries.remove(model_path).is_some();
        
        if removed {
            let mut stats = self.stats.write()
                .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on stats: {}", e))?;
            stats.current_entries = entries.len();
            debug!("Removed model from cache: {:?}", model_path);
        }
        
        Ok(removed)
    }
    
    /// Clear all entries from the cache
    pub fn clear(&self) -> Result<()> {
        let mut entries = self.entries.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on cache: {}", e))?;
        
        let count = entries.len();
        entries.clear();
        
        let mut stats = self.stats.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on stats: {}", e))?;
        stats.current_entries = 0;
        
        info!("Cleared {} entries from cache", count);
        Ok(())
    }
    
    /// Evict entries based on cache policy
    fn evict_entries(&self, entries: &mut HashMap<PathBuf, CacheEntry>) -> Result<()> {
        let mut to_evict = Vec::new();
        
        for (path, entry) in entries.iter() {
            // Evict if too old
            if entry.age() > self.config.max_age {
                to_evict.push(path.clone());
                continue;
            }
            
            // Evict if idle too long
            if entry.time_since_last_access() > self.config.max_idle_time {
                to_evict.push(path.clone());
                continue;
            }
        }
        
        // If still over capacity, evict least recently used
        if entries.len() - to_evict.len() >= self.config.max_entries {
            let mut entries_vec: Vec<_> = entries.iter().collect();
            entries_vec.sort_by_key(|(_, entry)| entry.last_accessed);
            
            let remaining_capacity = self.config.max_entries - to_evict.len();
            let to_remove = entries.len() - remaining_capacity;
            
            for (path, _) in entries_vec.iter().take(to_remove) {
                if !to_evict.contains(path) {
                    to_evict.push(path.to_path_buf());
                }
            }
        }
        
        // Perform eviction
        for path in to_evict {
            entries.remove(&path);
            self.record_eviction();
            debug!("Evicted model from cache: {:?}", path);
        }
        
        let mut stats = self.stats.write()
            .map_err(|e| anyhow::anyhow!("Failed to acquire write lock on stats: {}", e))?;
        stats.current_entries = entries.len();
        
        Ok(())
    }
    
    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        self.stats.read()
            .map(|stats| stats.clone())
            .unwrap_or_default()
    }
    
    /// Record a cache hit
    fn record_hit(&self) {
        if self.config.enable_stats {
            if let Ok(mut stats) = self.stats.write() {
                stats.hits += 1;
            }
        }
    }
    
    /// Record a cache miss
    fn record_miss(&self) {
        if self.config.enable_stats {
            if let Ok(mut stats) = self.stats.write() {
                stats.misses += 1;
            }
        }
    }
    
    /// Record a cache eviction
    fn record_eviction(&self) {
        if self.config.enable_stats {
            if let Ok(mut stats) = self.stats.write() {
                stats.evictions += 1;
            }
        }
    }
}

impl Default for ModelCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_creation() {
        let cache = ModelCache::new();
        let stats = cache.stats();
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 0);
    }

    #[test]
    fn test_cache_insert_and_get() {
        let cache = ModelCache::new();
        let model_path = PathBuf::from("/test/model");
        
        let model = ModelInference::new(512);
        let model_arc = Arc::new(model);
        
        cache.insert(model_path.clone(), model_arc.clone()).unwrap();
        
        let retrieved = cache.get(&model_path);
        assert!(retrieved.is_some());
    }

    #[test]
    fn test_cache_miss() {
        let cache = ModelCache::new();
        let model_path = PathBuf::from("/test/model");
        
        let retrieved = cache.get(&model_path);
        assert!(retrieved.is_none());
        
        let stats = cache.stats();
        assert_eq!(stats.misses, 0); // get() doesn't record misses
    }

    #[test]
    fn test_cache_clear() {
        let cache = ModelCache::new();
        let model_path = PathBuf::from("/test/model");
        
        let model = ModelInference::new(512);
        let model_arc = Arc::new(model);
        
        cache.insert(model_path.clone(), model_arc).unwrap();
        cache.clear().unwrap();
        
        let retrieved = cache.get(&model_path);
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_cache_stats_hit_rate() {
        let mut stats = CacheStats::default();
        stats.hits = 80;
        stats.misses = 20;
        
        assert!((stats.hit_rate() - 80.0).abs() < 0.1);
    }

    #[test]
    fn test_cache_config_default() {
        let config = CacheConfig::default();
        assert_eq!(config.max_entries, 4);
        assert_eq!(config.max_age, Duration::from_secs(3600));
    }
}
