use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Business metrics for PII operations
pub struct BusinessMetrics {
    metrics: Arc<Mutex<HashMap<String, f64>>>,
}

impl BusinessMetrics {
    /// Create new business metrics
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Record PII detection count
    pub fn record_detection(&self, pii_type: &str, count: usize) {
        let mut metrics = self.metrics.lock().unwrap();
        let key = format!("detection_{}_count", pii_type);
        *metrics.entry(key).or_insert(0.0) += count as f64;
    }

    /// Record transformation operation
    pub fn record_transformation(&self, transform_type: &str, count: usize) {
        let mut metrics = self.metrics.lock().unwrap();
        let key = format!("transformation_{}_count", transform_type);
        *metrics.entry(key).or_insert(0.0) += count as f64;
    }

    /// Record request count
    pub fn record_request(&self, endpoint: &str) {
        let mut metrics = self.metrics.lock().unwrap();
        let key = format!("request_{}_count", endpoint);
        *metrics.entry(key).or_insert(0.0) += 1.0;
    }

    /// Record error count
    pub fn record_error(&self, error_type: &str) {
        let mut metrics = self.metrics.lock().unwrap();
        let key = format!("error_{}_count", error_type);
        *metrics.entry(key).or_insert(0.0) += 1.0;
    }

    /// Record confidence score
    pub fn record_confidence(&self, confidence: f64) {
        let mut metrics = self.metrics.lock().unwrap();
        let key = "confidence_sum".to_string();
        *metrics.entry(key).or_insert(0.0) += confidence;
        
        let count_key = "confidence_count".to_string();
        *metrics.entry(count_key).or_insert(0.0) += 1.0;
    }

    /// Get average confidence score
    pub fn get_average_confidence(&self) -> Option<f64> {
        let metrics = self.metrics.lock().unwrap();
        let sum = metrics.get("confidence_sum")?;
        let count = metrics.get("confidence_count")?;
        
        if *count > 0.0 {
            Some(sum / count)
        } else {
            None
        }
    }

    /// Get detection count by PII type
    pub fn get_detection_count(&self, pii_type: &str) -> f64 {
        let metrics = self.metrics.lock().unwrap();
        let key = format!("detection_{}_count", pii_type);
        *metrics.get(&key).unwrap_or(&0.0)
    }

    /// Get transformation count by type
    pub fn get_transformation_count(&self, transform_type: &str) -> f64 {
        let metrics = self.metrics.lock().unwrap();
        let key = format!("transformation_{}_count", transform_type);
        *metrics.get(&key).unwrap_or(&0.0)
    }

    /// Get request count by endpoint
    pub fn get_request_count(&self, endpoint: &str) -> f64 {
        let metrics = self.metrics.lock().unwrap();
        let key = format!("request_{}_count", endpoint);
        *metrics.get(&key).unwrap_or(&0.0)
    }

    /// Get error count by type
    pub fn get_error_count(&self, error_type: &str) -> f64 {
        let metrics = self.metrics.lock().unwrap();
        let key = format!("error_{}_count", error_type);
        *metrics.get(&key).unwrap_or(&0.0)
    }

    /// Get all metrics
    pub fn get_all_metrics(&self) -> HashMap<String, f64> {
        let metrics = self.metrics.lock().unwrap();
        metrics.clone()
    }

    /// Reset all metrics
    pub fn reset(&self) {
        let mut metrics = self.metrics.lock().unwrap();
        metrics.clear();
    }
}

impl Default for BusinessMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_detection() {
        let metrics = BusinessMetrics::new();
        metrics.record_detection("email", 5);
        metrics.record_detection("email", 3);
        
        assert_eq!(metrics.get_detection_count("email"), 8.0);
    }

    #[test]
    fn test_record_transformation() {
        let metrics = BusinessMetrics::new();
        metrics.record_transformation("redaction", 10);
        metrics.record_transformation("redaction", 5);
        
        assert_eq!(metrics.get_transformation_count("redaction"), 15.0);
    }

    #[test]
    fn test_record_request() {
        let metrics = BusinessMetrics::new();
        metrics.record_request("/api/detect");
        metrics.record_request("/api/detect");
        metrics.record_request("/api/transform");
        
        assert_eq!(metrics.get_request_count("/api/detect"), 2.0);
        assert_eq!(metrics.get_request_count("/api/transform"), 1.0);
    }

    #[test]
    fn test_record_error() {
        let metrics = BusinessMetrics::new();
        metrics.record_error("ValidationError");
        metrics.record_error("ValidationError");
        metrics.record_error("UpstreamError");
        
        assert_eq!(metrics.get_error_count("ValidationError"), 2.0);
        assert_eq!(metrics.get_error_count("UpstreamError"), 1.0);
    }

    #[test]
    fn test_record_confidence() {
        let metrics = BusinessMetrics::new();
        metrics.record_confidence(0.9);
        metrics.record_confidence(0.8);
        metrics.record_confidence(0.95);
        
        let avg = metrics.get_average_confidence().unwrap();
        assert!((avg - 0.8833333333333333).abs() < 0.0001);
    }

    #[test]
    fn test_get_all_metrics() {
        let metrics = BusinessMetrics::new();
        metrics.record_detection("email", 5);
        metrics.record_transformation("redaction", 10);
        
        let all = metrics.get_all_metrics();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_reset() {
        let metrics = BusinessMetrics::new();
        metrics.record_detection("email", 5);
        metrics.reset();
        
        assert_eq!(metrics.get_detection_count("email"), 0.0);
    }
}
