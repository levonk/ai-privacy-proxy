use crate::exception::global::GlobalExceptionManager;
use crate::exception::pii_type::PIITypeExceptionManager;
use crate::exception::priority::PriorityResolver;
use crate::exception::regex::RegexMatcher;
use crate::exception::types::{
    ExceptionResult, ExceptionStats, GlobalException, PIITypeException,
    PriorityStrategy, RegexPattern,
};
use crate::exception::validation::ExceptionValidator;
use std::time::Instant;

/// Exception engine that coordinates all exception processing
pub struct ExceptionEngine {
    /// Regex pattern matcher
    regex_matcher: RegexMatcher,
    /// PII-type exception manager
    pii_type_manager: PIITypeExceptionManager,
    /// Global exception manager
    global_manager: GlobalExceptionManager,
    /// Priority resolver
    priority_resolver: PriorityResolver,
    /// Exception validator
    validator: ExceptionValidator,
    /// Priority strategy
    priority_strategy: PriorityStrategy,
}

impl ExceptionEngine {
    /// Create a new exception engine
    pub fn new() -> Self {
        Self {
            regex_matcher: RegexMatcher::new(),
            pii_type_manager: PIITypeExceptionManager::new(),
            global_manager: GlobalExceptionManager::new(),
            priority_resolver: PriorityResolver::new(),
            validator: ExceptionValidator::new(),
            priority_strategy: PriorityStrategy::HighestPriority,
        }
    }

    /// Create a new exception engine with custom priority strategy
    pub fn with_strategy(priority_strategy: PriorityStrategy) -> Self {
        Self {
            regex_matcher: RegexMatcher::new(),
            pii_type_manager: PIITypeExceptionManager::new(),
            global_manager: GlobalExceptionManager::new(),
            priority_resolver: PriorityResolver::new(),
            validator: ExceptionValidator::new(),
            priority_strategy,
        }
    }

    /// Add a regex pattern
    pub fn add_regex_pattern(&mut self, pattern: RegexPattern) -> Result<(), String> {
        // Validate the pattern
        let validation = self.validator.validate_regex_pattern(&pattern);
        if !validation.is_valid {
            return Err(format!("Pattern validation failed: {:?}", validation.errors));
        }

        self.regex_matcher.add_pattern(pattern).map_err(|e| e.to_string())
    }

    /// Add a PII-type exception
    pub fn add_pii_type_exception(&mut self, exception: PIITypeException) -> Result<(), String> {
        // Validate the exception
        let validation = self.validator.validate_pii_type_exception(&exception);
        if !validation.is_valid {
            return Err(format!("Exception validation failed: {:?}", validation.errors));
        }

        self.pii_type_manager
            .add_exception(exception)
            .map_err(|e| e.to_string())
    }

    /// Add a global exception
    pub fn add_global_exception(&mut self, exception: GlobalException) -> Result<(), String> {
        // Validate the exception
        let validation = self.validator.validate_global_exception(&exception);
        if !validation.is_valid {
            return Err(format!("Exception validation failed: {:?}", validation.errors));
        }

        self.global_manager
            .add_exception(exception)
            .map_err(|e| e.to_string())
    }

    /// Process text and apply exceptions
    pub fn process(&self, text: &str) -> ExceptionResult {
        let start_time = Instant::now();
        let mut all_matches = Vec::new();

        // Collect matches from all sources
        all_matches.extend(self.regex_matcher.match_all(text));
        all_matches.extend(self.pii_type_manager.match_all(text));
        all_matches.extend(self.global_manager.match_all(text));

        // Resolve conflicts based on priority strategy
        let resolved_matches = self.priority_resolver.resolve(&all_matches, self.priority_strategy);

        // Calculate statistics
        let processing_time = start_time.elapsed().as_millis() as u64;
        let stats = ExceptionStats {
            total_exceptions: self.regex_matcher.pattern_count()
                + self.pii_type_manager.exception_count()
                + self.global_manager.exception_count(),
            matched_exceptions: resolved_matches
                .iter()
                .map(|m| m.exception_id.clone())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            total_matches: resolved_matches.len(),
            regex_matches: self.regex_matcher.match_all(text).len(),
            pii_type_matches: self.pii_type_manager.match_all(text).len(),
            global_matches: self.global_manager.match_all(text).len(),
            processing_time_ms: processing_time,
        };

        ExceptionResult {
            matches: resolved_matches,
            processed_text: text.to_string(), // Text is preserved, exceptions are just marked
            stats,
        }
    }

    /// Process text for a specific PII type
    pub fn process_pii_type(&self, text: &str, pii_type: &str) -> ExceptionResult {
        let start_time = Instant::now();
        let mut all_matches = Vec::new();

        // Collect matches from all sources
        all_matches.extend(self.regex_matcher.match_all(text));
        all_matches.extend(self.pii_type_manager.match_pii_type(text, pii_type));
        all_matches.extend(self.global_manager.match_all(text));

        // Resolve conflicts
        let resolved_matches = self.priority_resolver.resolve(&all_matches, self.priority_strategy);

        // Calculate statistics
        let processing_time = start_time.elapsed().as_millis() as u64;
        let stats = ExceptionStats {
            total_exceptions: self.regex_matcher.pattern_count()
                + self.pii_type_manager.exception_count()
                + self.global_manager.exception_count(),
            matched_exceptions: resolved_matches
                .iter()
                .map(|m| m.exception_id.clone())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            total_matches: resolved_matches.len(),
            regex_matches: self.regex_matcher.match_all(text).len(),
            pii_type_matches: self.pii_type_manager.match_pii_type(text, pii_type).len(),
            global_matches: self.global_manager.match_all(text).len(),
            processing_time_ms: processing_time,
        };

        ExceptionResult {
            matches: resolved_matches,
            processed_text: text.to_string(),
            stats,
        }
    }

    /// Check if text should be excluded from transformation
    pub fn should_exclude(&self, text: &str) -> bool {
        self.regex_matcher.matches_any(text)
            || self.pii_type_manager.match_all(text).len() > 0
            || self.global_manager.matches_any(text)
    }

    /// Set the priority strategy
    pub fn set_priority_strategy(&mut self, strategy: PriorityStrategy) {
        self.priority_strategy = strategy;
    }

    /// Get the current priority strategy
    pub fn priority_strategy(&self) -> PriorityStrategy {
        self.priority_strategy
    }

    /// Clear all exceptions
    pub fn clear(&mut self) {
        self.regex_matcher.clear();
        self.pii_type_manager.clear();
        self.global_manager.clear();
    }

    /// Get statistics about the engine
    pub fn engine_stats(&self) -> ExceptionEngineStats {
        ExceptionEngineStats {
            regex_patterns: self.regex_matcher.pattern_count(),
            pii_type_exceptions: self.pii_type_manager.exception_count(),
            global_exceptions: self.global_manager.exception_count(),
            total_exceptions: self.regex_matcher.pattern_count()
                + self.pii_type_manager.exception_count()
                + self.global_manager.exception_count(),
        }
    }
}

impl Default for ExceptionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Exception engine statistics
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionEngineStats {
    pub regex_patterns: usize,
    pub pii_type_exceptions: usize,
    pub global_exceptions: usize,
    pub total_exceptions: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_regex_pattern() {
        let mut engine = ExceptionEngine::new();
        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        ).unwrap();
        
        assert!(engine.add_regex_pattern(pattern).is_ok());
    }

    #[test]
    fn test_add_invalid_pattern() {
        // Try to create an invalid pattern - this should fail at creation time
        let result = RegexPattern::new(
            "test".to_string(),
            r"[invalid".to_string(),
            "Invalid pattern".to_string(),
            10,
        );
        
        assert!(result.is_err());
    }

    #[test]
    fn test_process_text() {
        let mut engine = ExceptionEngine::new();
        let pattern = RegexPattern::new(
            "email".to_string(),
            r"\b[A-Za-z0-9._%+-]+@example\.com\b".to_string(),
            "Email pattern".to_string(),
            10,
        ).unwrap();
        
        engine.add_regex_pattern(pattern).unwrap();
        
        let text = "Contact test@example.com for support";
        let result = engine.process(text);
        
        assert_eq!(result.matches.len(), 1);
        assert_eq!(result.matches[0].matched_text, "test@example.com");
    }

    #[test]
    fn test_should_exclude() {
        let mut engine = ExceptionEngine::new();
        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        ).unwrap();
        
        engine.add_regex_pattern(pattern).unwrap();
        
        assert!(engine.should_exclude("This is a test"));
        assert!(!engine.should_exclude("This is not a match"));
    }

    #[test]
    fn test_engine_stats() {
        let mut engine = ExceptionEngine::new();
        
        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        ).unwrap();
        
        engine.add_regex_pattern(pattern).unwrap();
        
        let stats = engine.engine_stats();
        assert_eq!(stats.regex_patterns, 1);
        assert_eq!(stats.total_exceptions, 1);
    }

    #[test]
    fn test_priority_strategy() {
        let mut engine = ExceptionEngine::with_strategy(PriorityStrategy::HighestPriority);
        assert_eq!(engine.priority_strategy(), PriorityStrategy::HighestPriority);
        
        engine.set_priority_strategy(PriorityStrategy::LowestPriority);
        assert_eq!(engine.priority_strategy(), PriorityStrategy::LowestPriority);
    }

    #[test]
    fn test_clear() {
        let mut engine = ExceptionEngine::new();
        
        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        ).unwrap();
        
        engine.add_regex_pattern(pattern).unwrap();
        assert_eq!(engine.engine_stats().total_exceptions, 1);
        
        engine.clear();
        assert_eq!(engine.engine_stats().total_exceptions, 0);
    }
}
