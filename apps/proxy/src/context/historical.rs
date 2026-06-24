use crate::context::types::{ContextResult, ContextType};
use chrono::{DateTime, Utc};
use std::time::Duration;

/// Default threshold for historical dates (100 years)
const DEFAULT_HISTORICAL_THRESHOLD_YEARS: i64 = 100;

/// Historical date detector
pub struct HistoricalDetector {
    /// Threshold in years for considering a date as historical
    threshold_years: i64,
}

impl HistoricalDetector {
    /// Create a new historical detector with default threshold
    pub fn new() -> Self {
        Self {
            threshold_years: DEFAULT_HISTORICAL_THRESHOLD_YEARS,
        }
    }

    /// Create a new historical detector with custom threshold
    pub fn with_threshold(threshold_years: i64) -> Self {
        Self { threshold_years }
    }

    /// Check if a date is historical (before threshold)
    pub fn is_historical(&self, date: DateTime<Utc>) -> bool {
        let now = Utc::now();
        let threshold = now - Duration::from_secs((self.threshold_years * 365 * 24 * 60 * 60) as u64);
        date < threshold
    }

    /// Analyze a date and return context result
    pub fn analyze_date(&self, date: DateTime<Utc>) -> ContextResult {
        if self.is_historical(date) {
            let years_ago = (Utc::now() - date).num_days() / 365;
            ContextResult::new(
                ContextType::Historical,
                0.95,
                format!("Date is {} years ago, exceeding threshold of {} years", years_ago, self.threshold_years),
            )
        } else {
            ContextResult::new(
                ContextType::Personal,
                0.9,
                "Date is within recent time range".to_string(),
            )
        }
    }

    /// Analyze a date string and return context result
    pub fn analyze_date_str(&self, date_str: &str) -> Option<ContextResult> {
        // Try to parse the date string
        let date = DateTime::parse_from_rfc3339(date_str)
            .ok()?
            .with_timezone(&Utc);

        Some(self.analyze_date(date))
    }
}

impl Default for HistoricalDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_historical_detector_default() {
        let detector = HistoricalDetector::new();
        assert_eq!(detector.threshold_years, DEFAULT_HISTORICAL_THRESHOLD_YEARS);
    }

    #[test]
    fn test_historical_detector_custom_threshold() {
        let detector = HistoricalDetector::with_threshold(50);
        assert_eq!(detector.threshold_years, 50);
    }

    #[test]
    fn test_is_historical() {
        let detector = HistoricalDetector::with_threshold(50);
        
        // Historical date (100 years ago)
        let historical_date = Utc::now() - Duration::from_secs(100 * 365 * 24 * 60 * 60);
        assert!(detector.is_historical(historical_date));

        // Recent date (10 years ago)
        let recent_date = Utc::now() - Duration::from_secs(10 * 365 * 24 * 60 * 60);
        assert!(!detector.is_historical(recent_date));
    }

    #[test]
    fn test_analyze_date_historical() {
        let detector = HistoricalDetector::with_threshold(50);
        let historical_date = Utc::now() - Duration::from_secs(100 * 365 * 24 * 60 * 60);
        
        let result = detector.analyze_date(historical_date);
        assert_eq!(result.context_type, ContextType::Historical);
        assert!(result.confidence >= 0.9);
        assert!(result.reason.contains("years ago"));
    }

    #[test]
    fn test_analyze_date_recent() {
        let detector = HistoricalDetector::with_threshold(50);
        let recent_date = Utc::now() - Duration::from_secs(10 * 365 * 24 * 60 * 60);
        
        let result = detector.analyze_date(recent_date);
        assert_eq!(result.context_type, ContextType::Personal);
        assert!(result.confidence >= 0.9);
    }

    #[test]
    fn test_analyze_date_str() {
        let detector = HistoricalDetector::with_threshold(50);
        
        // Historical date
        let historical_str = "1920-01-01T00:00:00Z";
        let result = detector.analyze_date_str(historical_str);
        assert!(result.is_some());
        assert_eq!(result.unwrap().context_type, ContextType::Historical);

        // Invalid date
        let invalid_str = "not-a-date";
        let result = detector.analyze_date_str(invalid_str);
        assert!(result.is_none());
    }
}
