use crate::detection::types::PIIType;
use std::collections::HashMap;
use std::time::Duration;

/// Detection statistics tracking
#[derive(Debug, Clone, Default)]
pub struct DetectionStats {
    /// Total number of detections performed
    pub total_detections: usize,
    /// Total number of entities detected
    pub total_entities: usize,
    /// Statistics by PII type
    pub by_type: HashMap<PIIType, TypeStats>,
    /// Total processing time
    pub total_processing_time: Duration,
    /// Cache hits
    pub cache_hits: usize,
    /// Cache misses
    pub cache_misses: usize,
}

impl DetectionStats {
    /// Create new detection statistics
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a detection operation
    pub fn record_detection(&mut self, entity_count: usize, processing_time: Duration) {
        self.total_detections += 1;
        self.total_entities += entity_count;
        self.total_processing_time += processing_time;
    }

    /// Record detection of a specific PII type
    pub fn record_type(&mut self, pii_type: PIIType, confidence: f64) {
        let stats = self.by_type.entry(pii_type).or_insert_with(TypeStats::new);
        stats.count += 1;
        stats.total_confidence += confidence;
        if confidence > stats.max_confidence {
            stats.max_confidence = confidence;
        }
        if stats.min_confidence == 0.0 || confidence < stats.min_confidence {
            stats.min_confidence = confidence;
        }
    }

    /// Record a cache hit
    pub fn record_cache_hit(&mut self) {
        self.cache_hits += 1;
    }

    /// Record a cache miss
    pub fn record_cache_miss(&mut self) {
        self.cache_misses += 1;
    }

    /// Get average processing time
    pub fn avg_processing_time(&self) -> Duration {
        if self.total_detections == 0 {
            return Duration::from_secs(0);
        }
        self.total_processing_time / self.total_detections as u32
    }

    /// Get cache hit rate
    pub fn cache_hit_rate(&self) -> f64 {
        let total = self.cache_hits + self.cache_misses;
        if total == 0 {
            return 0.0;
        }
        self.cache_hits as f64 / total as f64
    }

    /// Get statistics for a specific PII type
    pub fn get_type_stats(&self, pii_type: PIIType) -> Option<&TypeStats> {
        self.by_type.get(&pii_type)
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Get a summary of statistics
    pub fn summary(&self) -> String {
        format!(
            "Total detections: {}, Total entities: {}, Avg processing time: {:?}, Cache hit rate: {:.2}%",
            self.total_detections,
            self.total_entities,
            self.avg_processing_time(),
            self.cache_hit_rate() * 100.0
        )
    }
}

/// Statistics for a specific PII type
#[derive(Debug, Clone, Default)]
pub struct TypeStats {
    /// Number of detections of this type
    pub count: usize,
    /// Total confidence score
    pub total_confidence: f64,
    /// Maximum confidence score
    pub max_confidence: f64,
    /// Minimum confidence score
    pub min_confidence: f64,
}

impl TypeStats {
    /// Create new type statistics
    pub fn new() -> Self {
        Self::default()
    }

    /// Get average confidence score
    pub fn avg_confidence(&self) -> f64 {
        if self.count == 0 {
            return 0.0;
        }
        self.total_confidence / self.count as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detection_stats_creation() {
        let stats = DetectionStats::new();
        assert_eq!(stats.total_detections, 0);
        assert_eq!(stats.total_entities, 0);
    }

    #[test]
    fn test_record_detection() {
        let mut stats = DetectionStats::new();
        stats.record_detection(5, Duration::from_millis(10));
        
        assert_eq!(stats.total_detections, 1);
        assert_eq!(stats.total_entities, 5);
        assert_eq!(stats.total_processing_time, Duration::from_millis(10));
    }

    #[test]
    fn test_record_type() {
        let mut stats = DetectionStats::new();
        stats.record_type(PIIType::Email, 0.95);
        stats.record_type(PIIType::Email, 0.85);
        
        let email_stats = stats.get_type_stats(PIIType::Email);
        assert!(email_stats.is_some());
        let email_stats = email_stats.unwrap();
        assert_eq!(email_stats.count, 2);
        assert!((email_stats.avg_confidence() - 0.9).abs() < 0.01); // Allow floating point error
    }

    #[test]
    fn test_cache_tracking() {
        let mut stats = DetectionStats::new();
        stats.record_cache_hit();
        stats.record_cache_hit();
        stats.record_cache_miss();
        
        assert_eq!(stats.cache_hits, 2);
        assert_eq!(stats.cache_misses, 1);
        assert_eq!(stats.cache_hit_rate(), 2.0 / 3.0);
    }

    #[test]
    fn test_avg_processing_time() {
        let mut stats = DetectionStats::new();
        stats.record_detection(5, Duration::from_millis(10));
        stats.record_detection(3, Duration::from_millis(20));
        
        let avg = stats.avg_processing_time();
        assert_eq!(avg, Duration::from_millis(15));
    }

    #[test]
    fn test_reset() {
        let mut stats = DetectionStats::new();
        stats.record_detection(5, Duration::from_millis(10));
        stats.record_type(PIIType::Email, 0.95);
        
        stats.reset();
        
        assert_eq!(stats.total_detections, 0);
        assert_eq!(stats.total_entities, 0);
        assert!(stats.by_type.is_empty());
    }

    #[test]
    fn test_summary() {
        let mut stats = DetectionStats::new();
        stats.record_detection(5, Duration::from_millis(10));
        stats.record_cache_hit();
        stats.record_cache_miss();
        
        let summary = stats.summary();
        assert!(summary.contains("Total detections: 1"));
        assert!(summary.contains("Total entities: 5"));
    }
}
