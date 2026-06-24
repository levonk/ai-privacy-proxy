// Unit tests for advanced transformation modules
// This file contains comprehensive tests for all advanced transformation features

use ai_privacy_proxy::detection::entity::PIIEntity;
use ai_privacy_proxy::detection::types::PIIType;
use ai_privacy_proxy::transformation::config::{TransformationConfig, TransformationParams, PIITransformationConfig};
use ai_privacy_proxy::transformation::modes::TransformationMode;
use ai_privacy_proxy::transformation::engine::TransformationEngine;
use ai_privacy_proxy::transformation::{
    advanced_date_perturb, advanced_custom_replace, apply_char_level_transform,
    apply_partial_transform, CharLevelPartialConfig, CharTransform, ContextAnalyzer,
    ContextAwareConfig, ContextType, DateRelationshipContext, generate_encryption_key,
    PartialTransformConfig, PatternTemplateRegistry, ReversibleHashContext, TestingValidator,
    TransformationChain, TransformationStep, ChainBuilder, TemplateRegistry, TemplateBuilder,
    TransformationTestSuite, PerformanceBenchmark,
};

#[test]
fn test_advanced_date_perturb_preserves_temporal_relationships() {
    let context = DateRelationshipContext::new();
    let date1 = chrono::NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
    let date2 = chrono::NaiveDate::from_ymd_opt(2024, 6, 20).unwrap();
    
    let dates = vec![
        ("date1".to_string(), date1),
        ("date2".to_string(), date2),
    ];
    
    let result = context.apply_uniform_offset(&dates);
    assert_eq!(result.len(), 2);
    
    // Check that the duration is preserved
    let original_duration = date2.signed_duration_since(date1);
    let new_duration = result[1].1.signed_duration_since(result[0].1);
    assert_eq!(original_duration, new_duration);
}

#[test]
fn test_reversible_hash_enables_analytics() {
    let mut context = ReversibleHashContext::new(
        "test_key".to_string(),
        "ENC_".to_string(),
    );
    
    let original = "sensitive_data";
    let encrypted = context.encrypt(original).unwrap();
    let decrypted = context.decrypt(&encrypted).unwrap();
    
    assert_eq!(original, decrypted);
    assert!(encrypted.starts_with("ENC_"));
}

#[test]
fn test_context_aware_applies_appropriate_modes() {
    let config = ContextAwareConfig::default();
    let analyzer = ContextAnalyzer::new();
    
    // Medical context should use stricter transformations
    let medical_text = "Patient John Doe was admitted";
    let entity = PIIEntity::new(PIIType::Other, 7, 15, 0.95, "John Doe".to_string());
    
    let context = analyzer.analyze_context(medical_text, &entity);
    let mode = config.get_mode_for_context(&context);
    
    assert_eq!(mode, TransformationMode::RedactFixedLength);
}

#[test]
fn test_advanced_custom_patterns_support_complex_regex() {
    let params = TransformationParams::AdvancedCustomPattern {
        pattern: r"(?P<area>\d{3})[-.\s]?(?P<exchange>\d{3})[-.\s]?(?P<number>\d{4})".to_string(),
        replacement: r"${area}-XXX-${number}".to_string(),
        capture_groups: true,
    };
    
    let result = advanced_custom_replace("555-123-4567", &params).unwrap();
    assert_eq!(result, "555-XXX-4567");
}

#[test]
fn test_partial_transformations_work_correctly() {
    let config = PartialTransformConfig::email_domain_only();
    let transformation_config = TransformationConfig::default();
    
    let entity = PIIEntity::new(PIIType::Email, 0, 16, 0.95, "test@example.com".to_string());
    let text = "Contact: test@example.com";
    
    let result = apply_partial_transform(text, &entity, &config, &transformation_config).unwrap();
    assert!(result.contains("test@"));
    assert!(!result.contains("example.com"));
}

#[test]
fn test_transformation_chaining_applies_in_sequence() {
    let mut chain = TransformationChain::new();
    
    chain.add_step(TransformationStep::new(
        TransformationMode::RedactSameLength,
        TransformationParams::RedactSameLength {
            char: "*".to_string(),
        },
    )).unwrap();
    
    chain.add_step(TransformationStep::new(
        TransformationMode::MaskFirstLast,
        TransformationParams::MaskFirstLast {
            first: 1,
            last: 1,
            mask_char: "X".to_string(),
        },
    )).unwrap();
    
    let result = chain.apply("hello").unwrap();
    // Should be transformed by both steps
    assert_ne!(result, "hello");
}

#[test]
fn test_transformation_templates_provide_common_patterns() {
    let registry = TemplateRegistry::new();
    
    let email_template = registry.get_template("email_mask_domain");
    assert!(email_template.is_some());
    
    let phone_template = registry.get_template("phone_mask_middle");
    assert!(phone_template.is_some());
}

#[test]
fn test_performance_is_acceptable_for_advanced_transformations() {
    let engine = TransformationEngine::with_default_config();
    let benchmark = PerformanceBenchmark::new(100);
    
    let result = benchmark.benchmark(
        &engine,
        "test@example.com",
        &[PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        )],
    );
    
    // Should complete 100 iterations in reasonable time
    assert!(result.throughput > 100.0); // At least 100 ops/sec
}

#[test]
fn test_all_advanced_transformations_integration() {
    let mut config = TransformationConfig::default();
    
    // Configure advanced transformations
    config.set_config(
        PIIType::Email,
        PIITransformationConfig {
            mode: TransformationMode::AdvancedCustomPattern,
            params: TransformationParams::AdvancedCustomPattern {
                pattern: r"([a-zA-Z0-9._%+-]+)@([a-zA-Z0-9.-]+\.[a-zA-Z]{2,})".to_string(),
                replacement: r"$1@***.$2".to_string(),
                capture_groups: true,
            },
        },
    );
    
    let engine = TransformationEngine::new(config);
    let entity = PIIEntity::new(
        PIIType::Email,
        0,
        16,
        0.95,
        "test@example.com".to_string(),
    );
    
    let result = engine.transform_entity("test@example.com", &entity);
    assert!(result.is_ok());
    
    let transformed = result.unwrap();
    assert!(transformed.contains("test@"));
    assert!(transformed.contains("***"));
}

#[test]
fn test_advanced_date_range_perturbation() {
    let params = TransformationParams::AdvancedDatePerturbation {
        preserve_year: true,
        max_days: 30,
        preserve_relationships: true,
    };
    
    let result = advanced_date_perturb("2024-06-15 to 2024-06-20", &params).unwrap();
    assert!(result.contains(" to "));
}

#[test]
fn test_reversible_hash_security() {
    let key1 = generate_encryption_key();
    let key2 = generate_encryption_key();
    
    assert_ne!(key1, key2);
    assert!(key1.len() > 20);
}

#[test]
fn test_context_analyzer_medical_context() {
    let analyzer = ContextAnalyzer::new();
    let text = "The patient underwent surgery at the hospital";
    let entity = PIIEntity::new(PIIType::Other, 4, 11, 0.95, "patient".to_string());
    
    let context = analyzer.analyze_context(text, &entity);
    assert_eq!(context, ContextType::Medical);
}

#[test]
fn test_pattern_template_registry() {
    let registry = PatternTemplateRegistry::new();
    
    let email_mask = registry.get_template("email_mask");
    assert!(email_mask.is_some());
    
    let result = registry.apply_template("email_mask", "test@example.com").unwrap();
    assert!(result.contains("***"));
}

#[test]
fn test_char_level_partial_transform() {
    let config = CharLevelPartialConfig::first_n(3, CharTransform::Asterisk);
    let result = apply_char_level_transform("hello", &config);
    assert_eq!(result, "***lo");
}

#[test]
fn test_chain_builder_fluent_api() {
    let chain = ChainBuilder::new()
        .add_mode(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        )
        .unwrap()
        .build();
    
    assert_eq!(chain.len(), 1);
}

#[test]
fn test_template_builder() {
    let template = TemplateBuilder::new("custom_email".to_string(), PIIType::Email)
        .description("Custom email template".to_string())
        .mode(TransformationMode::RedactSameLength)
        .build()
        .unwrap();
    
    assert_eq!(template.name, "custom_email");
    assert_eq!(template.pii_type, PIIType::Email);
}

#[test]
fn test_transformation_test_suite() {
    let suite = TransformationTestSuite::new();
    let engine = TransformationEngine::with_default_config();
    
    let results = suite.run_all(&engine);
    assert!(!results.is_empty());
}

#[test]
fn test_testing_validator_no_leak() {
    let config = TransformationConfig::default();
    let validator = TestingValidator::new(config);
    
    let result = validator.validate_no_leak("test@example.com", "****************");
    assert!(result);
}

#[test]
fn test_testing_validator_structure() {
    let config = TransformationConfig::default();
    let validator = TestingValidator::new(config);
    
    let result = validator.validate_structure("test", "test");
    assert!(result);
    
    let result = validator.validate_structure("test", "");
    assert!(!result);
}
