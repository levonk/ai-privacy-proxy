use crate::detection::types::PIIType;
use crate::transformation::modes::TransformationMode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Statistics for transformation operations
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransformationStats {
    /// Total number of transformations applied
    pub total_transformations: u64,
    /// Transformations by PII type
    pub by_pii_type: HashMap<String, u64>,
    /// Transformations by mode
    pub by_mode: HashMap<String, u64>,
    /// Total characters transformed
    pub total_chars_transformed: u64,
    /// Total bytes processed
    pub total_bytes_processed: u64,
    /// Number of validation failures
    pub validation_failures: u64,
    /// Average transformation time in nanoseconds
    pub avg_transformation_time_ns: u64,
    /// Number of errors during transformation
    pub transformation_errors: u64,
}

impl TransformationStats {
    /// Create new transformation statistics
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Record a transformation
    pub fn record_transformation(&mut self, pii_type: &PIIType, mode: &TransformationMode, chars: usize, bytes: usize) {
        self.total_transformations += 1;
        self.total_chars_transformed += chars as u64;
        self.total_bytes_processed += bytes as u64;
        
        *self.by_pii_type.entry(pii_type.to_string()).or_insert(0) += 1;
        *self.by_mode.entry(mode.to_string()).or_insert(0) += 1;
    }
    
    /// Record a validation failure
    pub fn record_validation_failure(&mut self) {
        self.validation_failures += 1;
    }
    
    /// Record a transformation error
    pub fn record_transformation_error(&mut self) {
        self.transformation_errors += 1;
    }
    
    /// Update average transformation time
    pub fn update_avg_time(&mut self, time_ns: u64) {
        // Simple moving average
        if self.total_transformations == 0 {
            self.avg_transformation_time_ns = time_ns;
        } else {
            self.avg_transformation_time_ns = 
                (self.avg_transformation_time_ns * (self.total_transformations - 1) + time_ns) / self.total_transformations;
        }
    }
    
    /// Get statistics for a specific PII type
    pub fn get_pii_type_stats(&self, pii_type: &PIIType) -> u64 {
        *self.by_pii_type.get(&pii_type.to_string()).unwrap_or(&0)
    }
    
    /// Get statistics for a specific mode
    pub fn get_mode_stats(&self, mode: &TransformationMode) -> u64 {
        *self.by_mode.get(&mode.to_string()).unwrap_or(&0)
    }
    
    /// Get success rate (transformations - errors) / transformations
    pub fn success_rate(&self) -> f64 {
        if self.total_transformations == 0 {
            0.0
        } else {
            let successful = self.total_transformations - self.transformation_errors;
            successful as f64 / self.total_transformations as f64
        }
    }
    
    /// Reset statistics
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    
    /// Merge another stats object into this one
    pub fn merge(&mut self, other: &TransformationStats) {
        self.total_transformations += other.total_transformations;
        self.total_chars_transformed += other.total_chars_transformed;
        self.total_bytes_processed += other.total_bytes_processed;
        self.validation_failures += other.validation_failures;
        self.transformation_errors += other.transformation_errors;
        
        // Merge by_pii_type
        for (k, v) in &other.by_pii_type {
            *self.by_pii_type.entry(k.clone()).or_insert(0) += v;
        }
        
        // Merge by_mode
        for (k, v) in &other.by_mode {
            *self.by_mode.entry(k.clone()).or_insert(0) += v;
        }
        
        // Recalculate average time
        if self.total_transformations > 0 {
            self.avg_transformation_time_ns = 
                (self.avg_transformation_time_ns + other.avg_transformation_time_ns) / 2;
        }
    }
}

/// Thread-safe transformation statistics
#[derive(Debug, Clone)]
pub struct ThreadSafeStats {
    inner: Arc<Mutex<TransformationStats>>,
}

impl ThreadSafeStats {
    /// Create new thread-safe statistics
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(TransformationStats::new())),
        }
    }
    
    /// Record a transformation (thread-safe)
    pub fn record_transformation(&self, pii_type: &PIIType, mode: &TransformationMode, chars: usize, bytes: usize) {
        let mut stats = self.inner.lock().unwrap();
        stats.record_transformation(pii_type, mode, chars, bytes);
    }
    
    /// Record a validation failure (thread-safe)
    pub fn record_validation_failure(&self) {
        let mut stats = self.inner.lock().unwrap();
        stats.record_validation_failure();
    }
    
    /// Record a transformation error (thread-safe)
    pub fn record_transformation_error(&self) {
        let mut stats = self.inner.lock().unwrap();
        stats.record_transformation_error();
    }
    
    /// Update average transformation time (thread-safe)
    pub fn update_avg_time(&self, time_ns: u64) {
        let mut stats = self.inner.lock().unwrap();
        stats.update_avg_time(time_ns);
    }
    
    /// Get a snapshot of the current statistics (thread-safe)
    pub fn snapshot(&self) -> TransformationStats {
        let stats = self.inner.lock().unwrap();
        stats.clone()
    }
    
    /// Reset statistics (thread-safe)
    pub fn reset(&self) {
        let mut stats = self.inner.lock().unwrap();
        stats.reset();
    }
}

impl Default for ThreadSafeStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_creation() {
        let stats = TransformationStats::new();
        assert_eq!(stats.total_transformations, 0);
    }

    #[test]
    fn test_record_transformation() {
        let mut stats = TransformationStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        
        assert_eq!(stats.total_transformations, 1);
        assert_eq!(stats.total_chars_transformed, 16);
        assert_eq!(stats.total_bytes_processed, 16);
        assert_eq!(stats.get_pii_type_stats(&PIIType::Email), 1);
        assert_eq!(stats.get_mode_stats(&TransformationMode::RedactSameLength), 1);
    }

    #[test]
    fn test_record_validation_failure() {
        let mut stats = TransformationStats::new();
        stats.record_validation_failure();
        
        assert_eq!(stats.validation_failures, 1);
    }

    #[test]
    fn test_record_transformation_error() {
        let mut stats = TransformationStats::new();
        stats.record_transformation_error();
        
        assert_eq!(stats.transformation_errors, 1);
    }

    #[test]
    fn test_update_avg_time() {
        let mut stats = TransformationStats::new();
        stats.update_avg_time(100);
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        
        assert_eq!(stats.avg_transformation_time_ns, 100);
    }

    #[test]
    fn test_success_rate() {
        let mut stats = TransformationStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        stats.record_transformation(&PIIType::Phone, &TransformationMode::MaskFirstLast, 12, 12);
        stats.record_transformation_error();
        
        let rate = stats.success_rate();
        assert_eq!(rate, 0.5); // 1 success out of 2 transformations
    }

    #[test]
    fn test_reset() {
        let mut stats = TransformationStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        stats.reset();
        
        assert_eq!(stats.total_transformations, 0);
    }

    #[test]
    fn test_merge() {
        let mut stats1 = TransformationStats::new();
        stats1.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        
        let mut stats2 = TransformationStats::new();
        stats2.record_transformation(&PIIType::Phone, &TransformationMode::MaskFirstLast, 12, 12);
        
        stats1.merge(&stats2);
        
        assert_eq!(stats1.total_transformations, 2);
        assert_eq!(stats1.get_pii_type_stats(&PIIType::Email), 1);
        assert_eq!(stats1.get_pii_type_stats(&PIIType::Phone), 1);
    }

    #[test]
    fn test_thread_safe_stats() {
        let stats = ThreadSafeStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        
        let snapshot = stats.snapshot();
        assert_eq!(snapshot.total_transformations, 1);
    }

    #[test]
    fn test_thread_safe_stats_reset() {
        let stats = ThreadSafeStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        stats.reset();
        
        let snapshot = stats.snapshot();
        assert_eq!(snapshot.total_transformations, 0);
    }

    #[test]
    fn test_serialization() {
        let mut stats = TransformationStats::new();
        stats.record_transformation(&PIIType::Email, &TransformationMode::RedactSameLength, 16, 16);
        
        let serialized = serde_json::to_string(&stats).unwrap();
        let deserialized: TransformationStats = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.total_transformations, 1);
    }
}
