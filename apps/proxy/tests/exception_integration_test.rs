use ai_privacy_proxy::exception::engine::ExceptionEngine;
use ai_privacy_proxy::exception::types::{GlobalException, PIITypeException, PriorityStrategy, RegexPattern};

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_full_exception_pipeline() {
        let mut engine = ExceptionEngine::new();

        // Add regex pattern
        let email_pattern = RegexPattern::new(
            "email_pattern".to_string(),
            r"\b[A-Za-z0-9._%+-]+@example\.com\b".to_string(),
            "Example.com email pattern".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(email_pattern).unwrap();

        // Add PII-type exception
        let pii_exception = PIITypeException {
            id: "phone_exception".to_string(),
            pii_type: "phone".to_string(),
            patterns: vec![r"\b555-\d{3}-\d{4}\b".to_string()],
            description: "Phone number exception".to_string(),
            priority: 5,
        };
        engine.add_pii_type_exception(pii_exception).unwrap();

        // Add global exception
        let global_exception = GlobalException {
            id: "company_name".to_string(),
            patterns: vec![r"\bAcme Corp\b".to_string()],
            description: "Company name exception".to_string(),
            priority: 15,
            apply_to_all_contexts: true,
        };
        engine.add_global_exception(global_exception).unwrap();

        // Test processing
        let text = "Contact test@example.com, call 555-123-4567, or visit Acme Corp";
        let result = engine.process(text);

        assert_eq!(result.matches.len(), 3);
        assert!(result.matches.iter().any(|m| m.matched_text == "test@example.com"));
        assert!(result.matches.iter().any(|m| m.matched_text == "555-123-4567"));
        assert!(result.matches.iter().any(|m| m.matched_text == "Acme Corp"));
    }

    #[test]
    fn test_priority_resolution() {
        let mut engine = ExceptionEngine::with_strategy(PriorityStrategy::HighestPriority);

        // Add overlapping patterns with different priorities
        let low_priority = RegexPattern::new(
            "low".to_string(),
            r"\btest\b".to_string(),
            "Low priority".to_string(),
            1,
        )
        .unwrap();
        engine.add_regex_pattern(low_priority).unwrap();

        let high_priority = RegexPattern::new(
            "high".to_string(),
            r"\btest\b".to_string(),
            "High priority".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(high_priority).unwrap();

        let text = "This is a test";
        let result = engine.process(text);

        // Should only keep the high priority match
        assert_eq!(result.matches.len(), 1);
        assert_eq!(result.matches[0].exception_id, "high");
    }

    #[test]
    fn test_pii_type_specific_processing() {
        let mut engine = ExceptionEngine::new();

        let email_exception = PIITypeException {
            id: "email_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\b[A-Za-z0-9._%+-]+@example\.com\b".to_string()],
            description: "Email exception".to_string(),
            priority: 10,
        };
        engine.add_pii_type_exception(email_exception).unwrap();

        let phone_exception = PIITypeException {
            id: "phone_exception".to_string(),
            pii_type: "phone".to_string(),
            patterns: vec![r"\b555-\d{3}-\d{4}\b".to_string()],
            description: "Phone exception".to_string(),
            priority: 5,
        };
        engine.add_pii_type_exception(phone_exception).unwrap();

        let text = "Email: test@example.com, Phone: 555-123-4567";
        let result = engine.process_pii_type(text, "email");

        // Should only match email exceptions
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
        )
        .unwrap();
        engine.add_regex_pattern(pattern).unwrap();

        assert!(engine.should_exclude("This is a test"));
        assert!(!engine.should_exclude("This is not a match"));
    }

    #[test]
    fn test_engine_statistics() {
        let mut engine = ExceptionEngine::new();

        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(pattern).unwrap();

        let pii_exception = PIITypeException {
            id: "pii_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest@example\.com\b".to_string()],
            description: "PII exception".to_string(),
            priority: 5,
        };
        engine.add_pii_type_exception(pii_exception).unwrap();

        let global_exception = GlobalException {
            id: "global_exception".to_string(),
            patterns: vec![r"\bAcme\b".to_string()],
            description: "Global exception".to_string(),
            priority: 15,
            apply_to_all_contexts: true,
        };
        engine.add_global_exception(global_exception).unwrap();

        let stats = engine.engine_stats();
        assert_eq!(stats.regex_patterns, 1);
        assert_eq!(stats.pii_type_exceptions, 1);
        assert_eq!(stats.global_exceptions, 1);
        assert_eq!(stats.total_exceptions, 3);
    }

    #[test]
    fn test_clear_engine() {
        let mut engine = ExceptionEngine::new();

        let pattern = RegexPattern::new(
            "test".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(pattern).unwrap();

        assert_eq!(engine.engine_stats().total_exceptions, 1);

        engine.clear();
        assert_eq!(engine.engine_stats().total_exceptions, 0);
    }

    #[test]
    fn test_priority_strategy_switching() {
        let mut engine = ExceptionEngine::new();

        let low_priority = RegexPattern::new(
            "low".to_string(),
            r"\btest\b".to_string(),
            "Low priority".to_string(),
            1,
        )
        .unwrap();
        engine.add_regex_pattern(low_priority).unwrap();

        let high_priority = RegexPattern::new(
            "high".to_string(),
            r"\btest\b".to_string(),
            "High priority".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(high_priority).unwrap();

        // Test highest priority strategy
        engine.set_priority_strategy(PriorityStrategy::HighestPriority);
        let result1 = engine.process("test");
        assert_eq!(result1.matches[0].exception_id, "high");

        // Test lowest priority strategy
        engine.set_priority_strategy(PriorityStrategy::LowestPriority);
        let result2 = engine.process("test");
        assert_eq!(result2.matches[0].exception_id, "low");
    }

    #[test]
    fn test_complex_text_processing() {
        let mut engine = ExceptionEngine::new();

        // Add multiple patterns
        let email_pattern = RegexPattern::new(
            "email".to_string(),
            r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b".to_string(),
            "Email pattern".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(email_pattern).unwrap();

        let phone_pattern = RegexPattern::new(
            "phone".to_string(),
            r"\b\d{3}-\d{3}-\d{4}\b".to_string(),
            "Phone pattern".to_string(),
            5,
        )
        .unwrap();
        engine.add_regex_pattern(phone_pattern).unwrap();

        let text = "Contact us at support@example.com or sales@test.org. Call 555-123-4567 or 555-987-6543.";
        let result = engine.process(text);

        assert_eq!(result.matches.len(), 4);
        assert!(result.stats.total_matches > 0);
        assert!(result.stats.processing_time_ms > 0);
    }

    #[test]
    fn test_validation_rejection() {
        let mut engine = ExceptionEngine::new();

        // Try to add an invalid pattern - this should fail at creation time
        let invalid_pattern = RegexPattern::new(
            "invalid".to_string(),
            r"[invalid(regex".to_string(),
            "Invalid pattern".to_string(),
            10,
        );

        // The pattern creation itself should fail
        assert!(invalid_pattern.is_err());
    }

    #[test]
    fn test_multiple_exception_types_interaction() {
        let mut engine = ExceptionEngine::new();

        // Add regex pattern
        let regex_pattern = RegexPattern::new(
            "regex".to_string(),
            r"\btest\b".to_string(),
            "Regex pattern".to_string(),
            10,
        )
        .unwrap();
        engine.add_regex_pattern(regex_pattern).unwrap();

        // Add PII-type exception
        let pii_exception = PIITypeException {
            id: "pii".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "PII exception".to_string(),
            priority: 5,
        };
        engine.add_pii_type_exception(pii_exception).unwrap();

        // Add global exception
        let global_exception = GlobalException {
            id: "global".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "Global exception".to_string(),
            priority: 15,
            apply_to_all_contexts: true,
        };
        engine.add_global_exception(global_exception).unwrap();

        let text = "This is a test";
        let result = engine.process(text);

        // Should have matches from all exception types
        // The priority resolution will keep the highest priority match
        // Since all three match the same text, we get the highest priority one
        assert!(result.matches.len() >= 1);
        // The highest priority should be the global exception (priority 15)
        assert_eq!(result.matches[0].exception_id, "global");
    }
}
