use crate::context::types::{ContextResult, ContextType};

/// Default confidence threshold for high confidence
const DEFAULT_HIGH_CONFIDENCE_THRESHOLD: f64 = 0.8;

/// Default confidence threshold for medium confidence
const DEFAULT_MEDIUM_CONFIDENCE_THRESHOLD: f64 = 0.5;

/// Confidence level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfidenceLevel {
    /// High confidence (>= 0.8)
    High,
    /// Medium confidence (>= 0.5 and < 0.8)
    Medium,
    /// Low confidence (< 0.5)
    Low,
}

impl ConfidenceLevel {
    /// Get confidence level from a score
    pub fn from_score(score: f64) -> Self {
        if score >= DEFAULT_HIGH_CONFIDENCE_THRESHOLD {
            ConfidenceLevel::High
        } else if score >= DEFAULT_MEDIUM_CONFIDENCE_THRESHOLD {
            ConfidenceLevel::Medium
        } else {
            ConfidenceLevel::Low
        }
    }

    /// Check if this level is at least the specified level
    pub fn is_at_least(&self, other: ConfidenceLevel) -> bool {
        match (self, other) {
            (ConfidenceLevel::High, _) => true,
            (ConfidenceLevel::Medium, ConfidenceLevel::Medium | ConfidenceLevel::Low) => true,
            (ConfidenceLevel::Low, ConfidenceLevel::Low) => true,
            _ => false,
        }
    }
}

/// Confidence calculator for context analysis
pub struct ConfidenceCalculator {
    /// High confidence threshold
    high_threshold: f64,
    /// Medium confidence threshold
    medium_threshold: f64,
}

impl ConfidenceCalculator {
    /// Create a new confidence calculator with default thresholds
    pub fn new() -> Self {
        Self {
            high_threshold: DEFAULT_HIGH_CONFIDENCE_THRESHOLD,
            medium_threshold: DEFAULT_MEDIUM_CONFIDENCE_THRESHOLD,
        }
    }

    /// Create a new confidence calculator with custom thresholds
    pub fn with_thresholds(high_threshold: f64, medium_threshold: f64) -> Self {
        Self {
            high_threshold,
            medium_threshold,
        }
    }

    /// Get confidence level from a score
    pub fn get_level(&self, score: f64) -> ConfidenceLevel {
        if score >= self.high_threshold {
            ConfidenceLevel::High
        } else if score >= self.medium_threshold {
            ConfidenceLevel::Medium
        } else {
            ConfidenceLevel::Low
        }
    }

    /// Combine multiple confidence scores using weighted average
    pub fn combine_scores(&self, scores: &[(f64, f64)]) -> f64 {
        if scores.is_empty() {
            return 0.0;
        }

        let total_weight: f64 = scores.iter().map(|(_, weight)| weight).sum();
        if total_weight == 0.0 {
            return 0.0;
        }

        let weighted_sum: f64 = scores.iter().map(|(score, weight)| score * weight).sum();
        weighted_sum / total_weight
    }

    /// Boost confidence based on multiple agreeing results
    pub fn boost_agreement(&self, results: &[&ContextResult]) -> f64 {
        if results.is_empty() {
            return 0.0;
        }

        // Count agreements
        let mut context_counts = std::collections::HashMap::new();
        for result in results {
            *context_counts.entry(result.context_type).or_insert(0) += 1;
        }

        // Find the most common context
        let max_count = context_counts.values().copied().max().unwrap_or(0);
        let total = results.len() as f64;

        // Boost based on agreement ratio
        let agreement_ratio = max_count as f64 / total;
        
        // Average confidence of agreeing results
        let agreeing_results: Vec<_> = results
            .iter()
            .filter(|r| context_counts.get(&r.context_type) == Some(&max_count))
            .collect();
        
        let avg_confidence: f64 = if agreeing_results.is_empty() {
            0.0
        } else {
            agreeing_results.iter().map(|r| r.confidence).sum::<f64>() / agreeing_results.len() as f64
        };

        // Combine agreement ratio with average confidence
        (agreement_ratio * 0.3) + (avg_confidence * 0.7)
    }

    /// Adjust confidence based on context type importance
    pub fn adjust_by_importance(&self, result: &ContextResult) -> f64 {
        let importance_multiplier = match result.context_type {
            ContextType::Historical => 1.0,  // Historical is reliable
            ContextType::Public => 1.0,     // Public is reliable
            ContextType::UserReference => 0.9, // User reference is slightly less reliable
            ContextType::Business => 0.8,    // Business context can be ambiguous
            ContextType::Personal => 0.7,    // Personal is the default/fallback
        };

        (result.confidence * importance_multiplier).min(1.0)
    }

    /// Get the high confidence threshold
    pub fn high_threshold(&self) -> f64 {
        self.high_threshold
    }

    /// Get the medium confidence threshold
    pub fn medium_threshold(&self) -> f64 {
        self.medium_threshold
    }
}

impl Default for ConfidenceCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidence_level_from_score() {
        assert_eq!(ConfidenceLevel::from_score(0.9), ConfidenceLevel::High);
        assert_eq!(ConfidenceLevel::from_score(0.8), ConfidenceLevel::High);
        assert_eq!(ConfidenceLevel::from_score(0.7), ConfidenceLevel::Medium);
        assert_eq!(ConfidenceLevel::from_score(0.5), ConfidenceLevel::Medium);
        assert_eq!(ConfidenceLevel::from_score(0.3), ConfidenceLevel::Low);
    }

    #[test]
    fn test_confidence_level_is_at_least() {
        assert!(ConfidenceLevel::High.is_at_least(ConfidenceLevel::High));
        assert!(ConfidenceLevel::High.is_at_least(ConfidenceLevel::Medium));
        assert!(ConfidenceLevel::High.is_at_least(ConfidenceLevel::Low));
        
        assert!(ConfidenceLevel::Medium.is_at_least(ConfidenceLevel::Medium));
        assert!(ConfidenceLevel::Medium.is_at_least(ConfidenceLevel::Low));
        assert!(!ConfidenceLevel::Medium.is_at_least(ConfidenceLevel::High));
        
        assert!(ConfidenceLevel::Low.is_at_least(ConfidenceLevel::Low));
        assert!(!ConfidenceLevel::Low.is_at_least(ConfidenceLevel::Medium));
        assert!(!ConfidenceLevel::Low.is_at_least(ConfidenceLevel::High));
    }

    #[test]
    fn test_confidence_calculator_default() {
        let calculator = ConfidenceCalculator::new();
        assert_eq!(calculator.high_threshold(), DEFAULT_HIGH_CONFIDENCE_THRESHOLD);
        assert_eq!(calculator.medium_threshold(), DEFAULT_MEDIUM_CONFIDENCE_THRESHOLD);
    }

    #[test]
    fn test_confidence_calculator_custom() {
        let calculator = ConfidenceCalculator::with_thresholds(0.9, 0.6);
        assert_eq!(calculator.high_threshold(), 0.9);
        assert_eq!(calculator.medium_threshold(), 0.6);
    }

    #[test]
    fn test_get_level() {
        let calculator = ConfidenceCalculator::new();
        assert_eq!(calculator.get_level(0.9), ConfidenceLevel::High);
        assert_eq!(calculator.get_level(0.7), ConfidenceLevel::Medium);
        assert_eq!(calculator.get_level(0.3), ConfidenceLevel::Low);
    }

    #[test]
    fn test_combine_scores() {
        let calculator = ConfidenceCalculator::new();
        
        let scores = vec![(0.8, 1.0), (0.9, 2.0), (0.7, 1.0)];
        let combined = calculator.combine_scores(&scores);
        
        // Weighted average: (0.8*1.0 + 0.9*2.0 + 0.7*1.0) / (1.0 + 2.0 + 1.0) = 3.3 / 4.0 = 0.825
        assert!((combined - 0.825).abs() < 0.01);
    }

    #[test]
    fn test_combine_scores_empty() {
        let calculator = ConfidenceCalculator::new();
        assert_eq!(calculator.combine_scores(&[]), 0.0);
    }

    #[test]
    fn test_boost_agreement() {
        let calculator = ConfidenceCalculator::new();
        
        let result1 = ContextResult::new(ContextType::Historical, 0.9, "Test".to_string());
        let result2 = ContextResult::new(ContextType::Historical, 0.85, "Test".to_string());
        let result3 = ContextResult::new(ContextType::Personal, 0.7, "Test".to_string());
        
        let boosted = calculator.boost_agreement(&[&result1, &result2, &result3]);
        
        // 2/3 agreement = 0.667, avg confidence = 0.875
        // Boosted = 0.667 * 0.3 + 0.875 * 0.7 = 0.2001 + 0.6125 = 0.8126
        assert!((boosted - 0.81).abs() < 0.01);
    }

    #[test]
    fn test_boost_agreement_empty() {
        let calculator = ConfidenceCalculator::new();
        assert_eq!(calculator.boost_agreement(&[]), 0.0);
    }

    #[test]
    fn test_adjust_by_importance() {
        let calculator = ConfidenceCalculator::new();
        
        let historical = ContextResult::new(ContextType::Historical, 0.8, "Test".to_string());
        let personal = ContextResult::new(ContextType::Personal, 0.8, "Test".to_string());
        
        let historical_adjusted = calculator.adjust_by_importance(&historical);
        let personal_adjusted = calculator.adjust_by_importance(&personal);
        
        assert_eq!(historical_adjusted, 0.8); // No adjustment
        assert!((personal_adjusted - 0.56).abs() < 0.01); // 0.8 * 0.7 = 0.56
    }
}
