use crate::exception::types::ExceptionStats;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Exception statistics tracker
#[derive(Debug, Clone)]
pub struct ExceptionStatsTracker {
    /// Overall statistics
    overall: Arc<Mutex<ExceptionStats>>,
    /// Per-exception statistics
    per_exception: Arc<Mutex<HashMap<String, ExceptionStats>>>,
    /// Per-PII-type statistics
    per_pii_type: Arc<Mutex<HashMap<String, ExceptionStats>>>,
}

impl ExceptionStatsTracker {
    /// Create a new exception statistics tracker
    pub fn new() -> Self {
        Self {
            overall: Arc::new(Mutex::new(ExceptionStats::default())),
            per_exception: Arc::new(Mutex::new(HashMap::new())),
            per_pii_type: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Record exception processing results
    pub fn record_processing(&self, stats: ExceptionStats) {
        // Update overall statistics
        {
            let mut overall = self.overall.lock().unwrap();
            overall.total_exceptions += stats.total_exceptions;
            overall.matched_exceptions += stats.matched_exceptions;
            overall.total_matches += stats.total_matches;
            overall.regex_matches += stats.regex_matches;
            overall.pii_type_matches += stats.pii_type_matches;
            overall.global_matches += stats.global_matches;
            overall.processing_time_ms += stats.processing_time_ms;
        }
    }

    /// Record a specific exception match
    pub fn record_exception_match(&self, exception_id: &str, pii_type: Option<&str>) {
        // Update per-exception statistics
        {
            let mut per_exception = self.per_exception.lock().unwrap();
            let stats = per_exception
                .entry(exception_id.to_string())
                .or_insert_with(ExceptionStats::default);
            stats.total_matches += 1;
            stats.matched_exceptions += 1;
        }

        // Update per-PII-type statistics if provided
        if let Some(pii_type) = pii_type {
            let mut per_pii_type = self.per_pii_type.lock().unwrap();
            let stats = per_pii_type
                .entry(pii_type.to_string())
                .or_insert_with(ExceptionStats::default);
            stats.total_matches += 1;
            stats.pii_type_matches += 1;
        }
    }

    /// Get overall statistics
    pub fn overall_stats(&self) -> ExceptionStats {
        self.overall.lock().unwrap().clone()
    }

    /// Get statistics for a specific exception
    pub fn exception_stats(&self, exception_id: &str) -> Option<ExceptionStats> {
        self.per_exception.lock().unwrap().get(exception_id).cloned()
    }

    /// Get statistics for a specific PII type
    pub fn pii_type_stats(&self, pii_type: &str) -> Option<ExceptionStats> {
        self.per_pii_type.lock().unwrap().get(pii_type).cloned()
    }

    /// Get all exception IDs with statistics
    pub fn exception_ids(&self) -> Vec<String> {
        self.per_exception
            .lock()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }

    /// Get all PII types with statistics
    pub fn pii_types(&self) -> Vec<String> {
        self.per_pii_type
            .lock()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    }

    /// Reset all statistics
    pub fn reset(&self) {
        let mut overall = self.overall.lock().unwrap();
        *overall = ExceptionStats::default();

        let mut per_exception = self.per_exception.lock().unwrap();
        per_exception.clear();

        let mut per_pii_type = self.per_pii_type.lock().unwrap();
        per_pii_type.clear();
    }

    /// Generate a summary report
    pub fn summary_report(&self) -> String {
        let overall = self.overall_stats();
        let exception_ids = self.exception_ids();
        let pii_types = self.pii_types();

        let mut report = String::new();
        report.push_str("Exception Statistics Summary\n");
        report.push_str("============================\n\n");
        report.push_str(&format!("Total Exceptions Evaluated: {}\n", overall.total_exceptions));
        report.push_str(&format!("Exceptions Matched: {}\n", overall.matched_exceptions));
        report.push_str(&format!("Total Matches: {}\n", overall.total_matches));
        report.push_str(&format!("Regex Matches: {}\n", overall.regex_matches));
        report.push_str(&format!("PII-Type Matches: {}\n", overall.pii_type_matches));
        report.push_str(&format!("Global Matches: {}\n", overall.global_matches));
        report.push_str(&format!(
            "Total Processing Time: {}ms\n",
            overall.processing_time_ms
        ));
        report.push_str(&format!(
            "Average Processing Time: {}ms\n",
            if overall.total_exceptions > 0 {
                overall.processing_time_ms / overall.total_exceptions as u64
            } else {
                0
            }
        ));
        report.push_str(&format!("Unique Exceptions: {}\n", exception_ids.len()));
        report.push_str(&format!("Unique PII Types: {}\n", pii_types.len()));

        report
    }

    /// Generate detailed report for a specific exception
    pub fn exception_report(&self, exception_id: &str) -> Option<String> {
        let stats = self.exception_stats(exception_id)?;
        
        let mut report = String::new();
        report.push_str(&format!("Exception Statistics: {}\n", exception_id));
        report.push_str("============================\n\n");
        report.push_str(&format!("Total Matches: {}\n", stats.total_matches));
        report.push_str(&format!("Matched Exceptions: {}\n", stats.matched_exceptions));
        report.push_str(&format!("Processing Time: {}ms\n", stats.processing_time_ms));

        Some(report)
    }

    /// Generate detailed report for a specific PII type
    pub fn pii_type_report(&self, pii_type: &str) -> Option<String> {
        let stats = self.pii_type_stats(pii_type)?;
        
        let mut report = String::new();
        report.push_str(&format!("PII Type Statistics: {}\n", pii_type));
        report.push_str("============================\n\n");
        report.push_str(&format!("Total Matches: {}\n", stats.total_matches));
        report.push_str(&format!("PII-Type Matches: {}\n", stats.pii_type_matches));
        report.push_str(&format!("Processing Time: {}ms\n", stats.processing_time_ms));

        Some(report)
    }

    /// Get statistics as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let data = serde_json::json!({
            "overall": *self.overall.lock().unwrap(),
            "per_exception": *self.per_exception.lock().unwrap(),
            "per_pii_type": *self.per_pii_type.lock().unwrap(),
        });
        serde_json::to_string_pretty(&data)
    }
}

impl Default for ExceptionStatsTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_processing() {
        let tracker = ExceptionStatsTracker::new();
        let stats = ExceptionStats {
            total_exceptions: 10,
            matched_exceptions: 5,
            total_matches: 20,
            regex_matches: 10,
            pii_type_matches: 5,
            global_matches: 5,
            processing_time_ms: 100,
        };

        tracker.record_processing(stats.clone());
        
        let overall = tracker.overall_stats();
        assert_eq!(overall.total_exceptions, 10);
        assert_eq!(overall.total_matches, 20);
    }

    #[test]
    fn test_record_exception_match() {
        let tracker = ExceptionStatsTracker::new();
        
        tracker.record_exception_match("test_exception", Some("email"));
        
        let exception_stats = tracker.exception_stats("test_exception").unwrap();
        assert_eq!(exception_stats.total_matches, 1);
        
        let pii_type_stats = tracker.pii_type_stats("email").unwrap();
        assert_eq!(pii_type_stats.total_matches, 1);
    }

    #[test]
    fn test_reset() {
        let tracker = ExceptionStatsTracker::new();
        let stats = ExceptionStats {
            total_exceptions: 10,
            matched_exceptions: 5,
            total_matches: 20,
            regex_matches: 10,
            pii_type_matches: 5,
            global_matches: 5,
            processing_time_ms: 100,
        };

        tracker.record_processing(stats);
        tracker.reset();
        
        let overall = tracker.overall_stats();
        assert_eq!(overall.total_exceptions, 0);
    }

    #[test]
    fn test_summary_report() {
        let tracker = ExceptionStatsTracker::new();
        let stats = ExceptionStats {
            total_exceptions: 10,
            matched_exceptions: 5,
            total_matches: 20,
            regex_matches: 10,
            pii_type_matches: 5,
            global_matches: 5,
            processing_time_ms: 100,
        };

        tracker.record_processing(stats);
        
        let report = tracker.summary_report();
        assert!(report.contains("Total Exceptions Evaluated: 10"));
        assert!(report.contains("Total Matches: 20"));
    }

    #[test]
    fn test_exception_report() {
        let tracker = ExceptionStatsTracker::new();
        tracker.record_exception_match("test_exception", None);
        
        let report = tracker.exception_report("test_exception");
        assert!(report.is_some());
        assert!(report.unwrap().contains("test_exception"));
    }

    #[test]
    fn test_to_json() {
        let tracker = ExceptionStatsTracker::new();
        let stats = ExceptionStats {
            total_exceptions: 10,
            matched_exceptions: 5,
            total_matches: 20,
            regex_matches: 10,
            pii_type_matches: 5,
            global_matches: 5,
            processing_time_ms: 100,
        };

        tracker.record_processing(stats);
        
        let json = tracker.to_json();
        assert!(json.is_ok());
        assert!(json.unwrap().contains("overall"));
    }
}
