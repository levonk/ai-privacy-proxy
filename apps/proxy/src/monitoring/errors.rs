use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Error record for tracking and analysis
#[derive(Debug, Clone)]
pub struct ErrorRecord {
    /// Error type
    pub error_type: String,
    
    /// Error code
    pub error_code: String,
    
    /// Error message (sanitized, no PII)
    pub message: String,
    
    /// Stack trace
    pub stack_trace: Option<String>,
    
    /// Context information
    pub context: HashMap<String, String>,
    
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// Severity
    pub severity: ErrorSeverity,
}

/// Error severity level
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Error tracking and aggregation
pub struct ErrorTracker {
    errors: Arc<Mutex<Vec<ErrorRecord>>>,
    error_counts: Arc<Mutex<HashMap<String, usize>>>,
    error_by_type: Arc<Mutex<HashMap<String, Vec<ErrorRecord>>>>,
}

impl ErrorTracker {
    /// Create a new error tracker
    pub fn new() -> Self {
        Self {
            errors: Arc::new(Mutex::new(Vec::new())),
            error_counts: Arc::new(Mutex::new(HashMap::new())),
            error_by_type: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Record an error
    pub fn record_error(&self, error: ErrorRecord) {
        let error_type = error.error_type.clone();
        
        // Add to errors list
        let mut errors = self.errors.lock().unwrap();
        errors.push(error.clone());
        
        // Update counts
        let mut error_counts = self.error_counts.lock().unwrap();
        *error_counts.entry(error_type.clone()).or_insert(0) += 1;
        
        // Add to type-specific list
        let mut error_by_type = self.error_by_type.lock().unwrap();
        error_by_type.entry(error_type).or_insert_with(Vec::new).push(error);
    }

    /// Record a simple error
    pub fn record_simple_error(
        &self,
        error_type: &str,
        error_code: &str,
        message: &str,
        severity: ErrorSeverity,
    ) {
        let error = ErrorRecord {
            error_type: error_type.to_string(),
            error_code: error_code.to_string(),
            message: message.to_string(),
            stack_trace: None,
            context: HashMap::new(),
            timestamp: chrono::Utc::now(),
            severity,
        };
        
        self.record_error(error);
    }

    /// Get all errors
    pub fn get_all_errors(&self) -> Vec<ErrorRecord> {
        let errors = self.errors.lock().unwrap();
        errors.clone()
    }

    /// Get errors by type
    pub fn get_errors_by_type(&self, error_type: &str) -> Vec<ErrorRecord> {
        let error_by_type = self.error_by_type.lock().unwrap();
        error_by_type.get(error_type).cloned().unwrap_or_default()
    }

    /// Get error count by type
    pub fn get_error_count(&self, error_type: &str) -> usize {
        let error_counts = self.error_counts.lock().unwrap();
        *error_counts.get(error_type).unwrap_or(&0)
    }

    /// Get total error count
    pub fn get_total_error_count(&self) -> usize {
        let errors = self.errors.lock().unwrap();
        errors.len()
    }

    /// Get errors by severity
    pub fn get_errors_by_severity(&self, severity: ErrorSeverity) -> Vec<ErrorRecord> {
        let errors = self.errors.lock().unwrap();
        errors
            .iter()
            .filter(|e| e.severity == severity)
            .cloned()
            .collect()
    }

    /// Get recent errors within a duration
    pub fn get_recent_errors(&self, duration: chrono::Duration) -> Vec<ErrorRecord> {
        let errors = self.errors.lock().unwrap();
        let cutoff = chrono::Utc::now() - duration;
        
        errors
            .iter()
            .filter(|e| e.timestamp > cutoff)
            .cloned()
            .collect()
    }

    /// Get error statistics
    pub fn get_error_stats(&self) -> ErrorStats {
        let errors = self.errors.lock().unwrap();
        let error_counts = self.error_counts.lock().unwrap();
        
        let total = errors.len();
        let critical = errors.iter().filter(|e| e.severity == ErrorSeverity::Critical).count();
        let high = errors.iter().filter(|e| e.severity == ErrorSeverity::High).count();
        let medium = errors.iter().filter(|e| e.severity == ErrorSeverity::Medium).count();
        let low = errors.iter().filter(|e| e.severity == ErrorSeverity::Low).count();
        
        let most_common_type = error_counts
            .iter()
            .max_by_key(|(_, &count)| count)
            .map(|(type_, _)| type_.clone());
        
        ErrorStats {
            total,
            critical,
            high,
            medium,
            low,
            most_common_type,
            unique_types: error_counts.len(),
        }
    }

    /// Clear old errors
    pub fn clear_old_errors(&self, duration: chrono::Duration) {
        let mut errors = self.errors.lock().unwrap();
        let cutoff = chrono::Utc::now() - duration;
        errors.retain(|e| e.timestamp > cutoff);
        
        // Rebuild counts and type mappings
        let mut error_counts = self.error_counts.lock().unwrap();
        let mut error_by_type = self.error_by_type.lock().unwrap();
        
        error_counts.clear();
        error_by_type.clear();
        
        for error in errors.iter() {
            *error_counts.entry(error.error_type.clone()).or_insert(0) += 1;
            error_by_type.entry(error.error_type.clone()).or_insert_with(Vec::new).push(error.clone());
        }
    }

    /// Clear all errors
    pub fn clear_all_errors(&self) {
        let mut errors = self.errors.lock().unwrap();
        errors.clear();
        
        let mut error_counts = self.error_counts.lock().unwrap();
        error_counts.clear();
        
        let mut error_by_type = self.error_by_type.lock().unwrap();
        error_by_type.clear();
    }
}

impl Default for ErrorTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Error statistics
#[derive(Debug, Clone)]
pub struct ErrorStats {
    pub total: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub most_common_type: Option<String>,
    pub unique_types: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_tracker() {
        let tracker = ErrorTracker::new();
        
        tracker.record_simple_error("TestError", "ERR001", "Test error message", ErrorSeverity::Medium);
        
        assert_eq!(tracker.get_total_error_count(), 1);
        assert_eq!(tracker.get_error_count("TestError"), 1);
    }

    #[test]
    fn test_error_by_type() {
        let tracker = ErrorTracker::new();
        
        tracker.record_simple_error("TestError", "ERR001", "Test error message", ErrorSeverity::Medium);
        tracker.record_simple_error("TestError", "ERR002", "Another test error", ErrorSeverity::High);
        
        let errors = tracker.get_errors_by_type("TestError");
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn test_error_by_severity() {
        let tracker = ErrorTracker::new();
        
        tracker.record_simple_error("TestError", "ERR001", "Test error message", ErrorSeverity::Critical);
        tracker.record_simple_error("TestError", "ERR002", "Another test error", ErrorSeverity::Medium);
        
        let critical = tracker.get_errors_by_severity(ErrorSeverity::Critical);
        assert_eq!(critical.len(), 1);
    }

    #[test]
    fn test_error_stats() {
        let tracker = ErrorTracker::new();
        
        tracker.record_simple_error("TestError", "ERR001", "Test error message", ErrorSeverity::Critical);
        tracker.record_simple_error("TestError", "ERR002", "Another test error", ErrorSeverity::Medium);
        tracker.record_simple_error("OtherError", "ERR003", "Other error", ErrorSeverity::Low);
        
        let stats = tracker.get_error_stats();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.critical, 1);
        assert_eq!(stats.medium, 1);
        assert_eq!(stats.low, 1);
        assert_eq!(stats.unique_types, 2);
    }

    #[test]
    fn test_clear_old_errors() {
        let tracker = ErrorTracker::new();
        
        tracker.record_simple_error("TestError", "ERR001", "Test error message", ErrorSeverity::Medium);
        
        std::thread::sleep(std::time::Duration::from_millis(10));
        tracker.clear_old_errors(chrono::Duration::milliseconds(5));
        
        assert_eq!(tracker.get_total_error_count(), 0);
    }
}
