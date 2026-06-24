use crate::context::types::ContextType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Context analysis statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContextStats {
    /// Total number of analyses performed
    pub total_analyses: u64,
    /// Count by context type
    pub context_type_counts: HashMap<String, u64>,
    /// Average confidence score
    pub average_confidence: f64,
    /// High confidence count
    pub high_confidence_count: u64,
    /// Medium confidence count
    pub medium_confidence_count: u64,
    /// Low confidence count
    pub low_confidence_count: u64,
    /// Analysis duration in milliseconds
    pub total_duration_ms: u64,
}

impl ContextStats {
    /// Create new context stats
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a context analysis
    pub fn record_analysis(&mut self, context_type: ContextType, confidence: f64, duration_ms: u64) {
        self.total_analyses += 1;
        
        // Update context type count
        let type_key = context_type.to_string();
        *self.context_type_counts.entry(type_key).or_insert(0) += 1;

        // Update confidence stats
        self.update_confidence_stats(confidence);

        // Update duration
        self.total_duration_ms += duration_ms;
    }

    /// Update confidence statistics
    fn update_confidence_stats(&mut self, confidence: f64) {
        // Update average confidence
        let total = self.total_analyses as f64;
        self.average_confidence = 
            (self.average_confidence * (total - 1.0) + confidence) / total;

        // Update confidence level counts
        if confidence >= 0.8 {
            self.high_confidence_count += 1;
        } else if confidence >= 0.5 {
            self.medium_confidence_count += 1;
        } else {
            self.low_confidence_count += 1;
        }
    }

    /// Get count for a specific context type
    pub fn get_context_type_count(&self, context_type: ContextType) -> u64 {
        self.context_type_counts
            .get(&context_type.to_string())
            .copied()
            .unwrap_or(0)
    }

    /// Get the percentage of analyses for a context type
    pub fn get_context_type_percentage(&self, context_type: ContextType) -> f64 {
        if self.total_analyses == 0 {
            return 0.0;
        }
        let count = self.get_context_type_count(context_type);
        (count as f64 / self.total_analyses as f64) * 100.0
    }

    /// Get average analysis duration in milliseconds
    pub fn get_average_duration_ms(&self) -> f64 {
        if self.total_analyses == 0 {
            return 0.0;
        }
        self.total_duration_ms as f64 / self.total_analyses as f64
    }

    /// Get high confidence percentage
    pub fn get_high_confidence_percentage(&self) -> f64 {
        if self.total_analyses == 0 {
            return 0.0;
        }
        (self.high_confidence_count as f64 / self.total_analyses as f64) * 100.0
    }

    /// Get medium confidence percentage
    pub fn get_medium_confidence_percentage(&self) -> f64 {
        if self.total_analyses == 0 {
            return 0.0;
        }
        (self.medium_confidence_count as f64 / self.total_analyses as f64) * 100.0
    }

    /// Get low confidence percentage
    pub fn get_low_confidence_percentage(&self) -> f64 {
        if self.total_analyses == 0 {
            return 0.0;
        }
        (self.low_confidence_count as f64 / self.total_analyses as f64) * 100.0
    }

    /// Reset statistics
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Merge with another stats object
    pub fn merge(&mut self, other: ContextStats) {
        self.total_analyses += other.total_analyses;
        self.total_duration_ms += other.total_duration_ms;
        self.high_confidence_count += other.high_confidence_count;
        self.medium_confidence_count += other.medium_confidence_count;
        self.low_confidence_count += other.low_confidence_count;

        // Merge context type counts
        for (key, count) in other.context_type_counts {
            *self.context_type_counts.entry(key).or_insert(0) += count;
        }

        // Recalculate average confidence
        if self.total_analyses > 0 {
            let total_weight = self.high_confidence_count as f64 * 0.9
                + self.medium_confidence_count as f64 * 0.65
                + self.low_confidence_count as f64 * 0.25;
            self.average_confidence = total_weight / self.total_analyses as f64;
        }
    }

    /// Get a summary of the statistics
    pub fn summary(&self) -> String {
        format!(
            "ContextStats: {} analyses, avg confidence: {:.2}, avg duration: {:.2}ms",
            self.total_analyses,
            self.average_confidence,
            self.get_average_duration_ms()
        )
    }
}

/// Context analysis timer for measuring duration
pub struct ContextTimer {
    start: std::time::Instant,
}

impl ContextTimer {
    /// Start a new timer
    pub fn start() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }

    /// Stop the timer and return duration in milliseconds
    pub fn stop(self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}

impl Default for ContextTimer {
    fn default() -> Self {
        Self::start()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_stats_new() {
        let stats = ContextStats::new();
        assert_eq!(stats.total_analyses, 0);
        assert_eq!(stats.average_confidence, 0.0);
    }

    #[test]
    fn test_record_analysis() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        
        assert_eq!(stats.total_analyses, 1);
        assert_eq!(stats.get_context_type_count(ContextType::Historical), 1);
        assert_eq!(stats.high_confidence_count, 1);
        assert_eq!(stats.total_duration_ms, 10);
    }

    #[test]
    fn test_record_multiple_analyses() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        stats.record_analysis(ContextType::Personal, 0.7, 20);
        stats.record_analysis(ContextType::Business, 0.4, 30);
        
        assert_eq!(stats.total_analyses, 3);
        assert_eq!(stats.high_confidence_count, 1);
        assert_eq!(stats.medium_confidence_count, 1);
        assert_eq!(stats.low_confidence_count, 1);
        assert!((stats.average_confidence - 0.667).abs() < 0.01);
    }

    #[test]
    fn test_get_context_type_percentage() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        stats.record_analysis(ContextType::Historical, 0.8, 10);
        stats.record_analysis(ContextType::Personal, 0.7, 10);
        
        let percentage = stats.get_context_type_percentage(ContextType::Historical);
        assert!((percentage - 66.67).abs() < 0.1);
    }

    #[test]
    fn test_get_average_duration_ms() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        stats.record_analysis(ContextType::Personal, 0.7, 20);
        
        let avg = stats.get_average_duration_ms();
        assert!((avg - 15.0).abs() < 0.1);
    }

    #[test]
    fn test_get_confidence_percentages() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        stats.record_analysis(ContextType::Personal, 0.7, 10);
        stats.record_analysis(ContextType::Business, 0.4, 10);
        
        assert!((stats.get_high_confidence_percentage() - 33.33).abs() < 0.1);
        assert!((stats.get_medium_confidence_percentage() - 33.33).abs() < 0.1);
        assert!((stats.get_low_confidence_percentage() - 33.33).abs() < 0.1);
    }

    #[test]
    fn test_reset() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        stats.reset();
        
        assert_eq!(stats.total_analyses, 0);
        assert_eq!(stats.average_confidence, 0.0);
    }

    #[test]
    fn test_merge() {
        let mut stats1 = ContextStats::new();
        stats1.record_analysis(ContextType::Historical, 0.9, 10);
        
        let mut stats2 = ContextStats::new();
        stats2.record_analysis(ContextType::Personal, 0.7, 20);
        
        stats1.merge(stats2);
        
        assert_eq!(stats1.total_analyses, 2);
        assert_eq!(stats1.get_context_type_count(ContextType::Historical), 1);
        assert_eq!(stats1.get_context_type_count(ContextType::Personal), 1);
    }

    #[test]
    fn test_summary() {
        let mut stats = ContextStats::new();
        stats.record_analysis(ContextType::Historical, 0.9, 10);
        
        let summary = stats.summary();
        assert!(summary.contains("1 analyses"));
        assert!(summary.contains("avg confidence"));
    }

    #[test]
    fn test_context_timer() {
        let timer = ContextTimer::start();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let duration = timer.stop();
        
        assert!(duration >= 10);
    }
}
