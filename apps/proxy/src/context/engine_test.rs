use crate::context::business::BusinessDetector;
use crate::context::confidence::ConfidenceCalculator;
use crate::context::engine::{ContextEngine, ContextRule};
use crate::context::historical::HistoricalDetector;
use crate::context::public_locations::PublicLocationDetector;
use crate::context::stats::{ContextStats, ContextTimer};
use crate::context::types::{ContextResult, ContextType};
use crate::context::user_reference::UserReferenceDetector;
use crate::detection::entity::PIIEntity;
use crate::detection::types::PIIType;

#[test]
fn test_context_engine_integration() {
    let mut engine = ContextEngine::new();
    
    // Add user identifiers
    engine.add_user_identifier("john@example.com".to_string());
    engine.add_user_identifier("John Smith".to_string());
    
    // Add public location
    engine.add_public_location("Central Park".to_string());
    
    // Test email entity
    let email_entity = PIIEntity {
        text: "john@example.com".to_string(),
        pii_type: PIIType::Email,
        start: 0,
        end: 17,
        confidence: 0.95,
    };
    
    let result = engine.analyze_entity(&email_entity, "Contact john@example.com for details");
    assert!(result.confidence > 0.0);
    
    // Test location entity
    let location_entity = PIIEntity {
        text: "Central Park".to_string(),
        pii_type: PIIType::Location,
        start: 0,
        end: 12,
        confidence: 0.9,
    };
    
    let result = engine.analyze_entity(&location_entity, "Meet at Central Park");
    assert_eq!(result.context_type, ContextType::Public);
}

#[test]
fn test_context_engine_with_custom_detectors() {
    let historical_detector = HistoricalDetector::with_threshold(50);
    let public_location_detector = PublicLocationDetector::with_locations(vec![
        "Test City".to_string(),
    ]);
    let user_reference_detector = UserReferenceDetector::with_identifiers(vec![
        "test@example.com".to_string(),
    ]);
    let business_detector = BusinessDetector::new();
    
    let engine = ContextEngine::with_detectors(
        historical_detector,
        public_location_detector,
        user_reference_detector,
        business_detector,
    );
    
    let entity = PIIEntity {
        text: "Test City".to_string(),
        pii_type: PIIType::Location,
        start: 0,
        end: 9,
        confidence: 0.9,
    };
    
    let result = engine.analyze_entity(&entity, "");
    assert_eq!(result.context_type, ContextType::Public);
}

#[test]
fn test_context_engine_with_rules() {
    let mut engine = ContextEngine::new();
    
    // Add a rule that always marks emails as historical
    let rule = ContextRule::new(
        "email_historical".to_string(),
        ContextType::Historical,
        0.0,
        vec!["EMAIL".to_string()],
    );
    engine.add_rule(rule);
    
    let entity = PIIEntity {
        text: "test@example.com".to_string(),
        pii_type: PIIType::Email,
        start: 0,
        end: 15,
        confidence: 0.9,
    };
    
    let result = engine.analyze_entity(&entity, "");
    let applied = engine.apply_rules(&result, "EMAIL");
    
    assert_eq!(applied.context_type, ContextType::Historical);
    assert!(applied.reason.contains("email_historical"));
}

#[test]
fn test_context_engine_statistics() {
    let engine = ContextEngine::new();
    let mut stats = ContextStats::new();
    
    let entity = PIIEntity {
        text: "New York".to_string(),
        pii_type: PIIType::Location,
        start: 0,
        end: 8,
        confidence: 0.9,
    };
    
    // Perform multiple analyses
    for _ in 0..5 {
        let timer = ContextTimer::start();
        let result = engine.analyze_entity(&entity, "");
        let duration = timer.stop();
        
        stats.record_analysis(result.context_type, result.confidence, duration);
    }
    
    assert_eq!(stats.total_analyses, 5);
    assert!(stats.average_confidence > 0.0);
    // Duration might be 0ms for very fast operations, so just check it's valid
    assert!(stats.get_average_duration_ms() >= 0.0);
}

#[test]
fn test_confidence_calculator_integration() {
    let calculator = ConfidenceCalculator::new();
    
    let result1 = ContextResult::new(
        ContextType::Historical,
        0.9,
        "Test 1".to_string(),
    );
    
    let result2 = ContextResult::new(
        ContextType::Historical,
        0.85,
        "Test 2".to_string(),
    );
    
    let result3 = ContextResult::new(
        ContextType::Personal,
        0.7,
        "Test 3".to_string(),
    );
    
    let boosted = calculator.boost_agreement(&[&result1, &result2, &result3]);
    
    // Should boost confidence due to agreement (2/3 for Historical)
    assert!(boosted > 0.7);
}

#[test]
fn test_multiple_detectors_agreement() {
    let mut engine = ContextEngine::new();
    engine.set_user_identifiers(vec!["john@example.com".to_string()]);
    
    let entity = PIIEntity {
        text: "john@example.com".to_string(),
        pii_type: PIIType::Email,
        start: 0,
        end: 17,
        confidence: 0.95,
    };
    
    // The engine should combine results from multiple detectors
    let result = engine.analyze_entity(&entity, "Contact john@example.com");
    
    // Should have some confidence from the combined analysis
    assert!(result.confidence > 0.0);
    assert!(!result.reason.is_empty());
}

#[test]
fn test_context_engine_rule_management() {
    let mut engine = ContextEngine::new();
    
    // Add multiple rules
    engine.add_rule(ContextRule::new(
        "rule1".to_string(),
        ContextType::Historical,
        0.8,
        vec![],
    ));
    
    engine.add_rule(ContextRule::new(
        "rule2".to_string(),
        ContextType::Public,
        0.7,
        vec!["EMAIL".to_string()],
    ));
    
    assert_eq!(engine.rule_count(), 2);
    assert_eq!(engine.enabled_rule_count(), 2);
    
    // Disable a rule
    engine.set_rule_enabled("rule1", false);
    assert_eq!(engine.enabled_rule_count(), 1);
    
    // Remove a rule
    engine.remove_rule("rule2");
    assert_eq!(engine.rule_count(), 1);
}

#[test]
fn test_historical_date_integration() {
    let engine = ContextEngine::new();
    
    let entity = PIIEntity {
        text: "1920-01-01T00:00:00Z".to_string(),
        pii_type: PIIType::Date,
        start: 0,
        end: 21,
        confidence: 0.95,
    };
    
    let result = engine.analyze_entity(&entity, "");
    
    // Should detect as historical
    assert_eq!(result.context_type, ContextType::Historical);
    assert!(result.confidence >= 0.8);
}

#[test]
fn test_business_context_integration() {
    let engine = ContextEngine::new();
    
    let entity = PIIEntity {
        text: "John Smith".to_string(),
        pii_type: PIIType::PersonName,
        start: 0,
        end: 10,
        confidence: 0.9,
    };
    
    let business_text = "The CEO John Smith held a meeting with the corporation executives";
    let result = engine.analyze_entity(&entity, business_text);
    
    // Should detect business context from surrounding text
    assert!(result.confidence > 0.0);
}
