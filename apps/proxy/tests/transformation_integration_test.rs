use ai_privacy_proxy::detection::entity::PIIEntity;
use ai_privacy_proxy::detection::types::PIIType;
use ai_privacy_proxy::transformation::config::{PIITransformationConfig, TransformationConfig, TransformationParams};
use ai_privacy_proxy::transformation::engine::TransformationEngine;
use ai_privacy_proxy::transformation::modes::TransformationMode;
use serde_json;

#[test]
fn test_transformation_integration() {
    // Load test fixtures
    let fixtures_json = std::fs::read_to_string("tests/fixtures/transformation_samples.json")
        .expect("Failed to load test fixtures");
    
    let fixtures: serde_json::Value = serde_json::from_str(&fixtures_json)
        .expect("Failed to parse test fixtures");
    
    let test_cases = fixtures["test_cases"].as_array()
        .expect("test_cases should be an array");
    
    for test_case in test_cases {
        let name = test_case["name"].as_str().unwrap();
        let input_text = test_case["input_text"].as_str().unwrap();
        let expected = test_case["expected_transformation"].as_str().unwrap();
        
        // Parse entities
        let entities: Vec<PIIEntity> = if let Some(entities_array) = test_case["entities"].as_array() {
            entities_array.iter().map(|entity| {
                let pii_type_str = entity["pii_type"].as_str().unwrap();
                let pii_type = PIIType::from_str(pii_type_str)
                    .unwrap_or_else(|| PIIType::Other);
                
                PIIEntity::new(
                    pii_type,
                    entity["start"].as_u64().unwrap() as usize,
                    entity["end"].as_u64().unwrap() as usize,
                    entity["confidence"].as_f64().unwrap(),
                    input_text[entity["start"].as_u64().unwrap() as usize..entity["end"].as_u64().unwrap() as usize].to_string(),
                )
            }).collect()
        } else {
            vec![]
        };
        
        // Create transformation engine with appropriate config
        let config = create_config_for_mode(test_case["mode"].as_str().unwrap());
        let engine = TransformationEngine::new(config);
        
        // Apply transformation
        let result = engine.transform_text(input_text, &entities);
        
        let skip_exact = test_case["skip_exact_match"].as_bool().unwrap_or(false);
        
        match result {
            Ok(transformed) => {
                // For modes that produce deterministic output, check exact match
                // For others, just check that transformation occurred
                if is_deterministic_mode(test_case["mode"].as_str().unwrap()) && !skip_exact {
                    assert_eq!(transformed, expected, "Test case '{}' failed", name);
                } else {
                    // For non-deterministic modes or skipped exact match, just check that something changed
                    if !entities.is_empty() {
                        assert_ne!(transformed, input_text, "Test case '{}' should have transformed text", name);
                        // Check that the entity region was transformed
                        for entity in &entities {
                            let original_region = &input_text[entity.start..entity.end];
                            let transformed_region = &transformed[entity.start..entity.end.min(transformed.len())];
                            assert_ne!(transformed_region, original_region, 
                                       "Test case '{}' should have transformed entity region", name);
                        }
                    }
                }
            }
            Err(e) => {
                panic!("Test case '{}' failed with error: {}", name, e);
            }
        }
    }
}

#[test]
fn test_performance_benchmarks() {
    let fixtures_json = std::fs::read_to_string("tests/fixtures/transformation_samples.json")
        .expect("Failed to load test fixtures");
    
    let fixtures: serde_json::Value = serde_json::from_str(&fixtures_json)
        .expect("Failed to parse test fixtures");
    
    let benchmarks = &fixtures["performance_benchmarks"];
    
    for (key, benchmark) in benchmarks.as_object().unwrap() {
        let input = benchmark["input"].as_str().unwrap();
        let max_time_ms = benchmark["max_time_ms"].as_u64().unwrap();
        
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        
        let start = std::time::Instant::now();
        let result = engine.transform_text(input, &[]);
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Benchmark '{}' failed", key);
        assert!(duration.as_millis() <= max_time_ms as u128, 
                "Benchmark '{}' exceeded time limit: {}ms > {}ms", 
                key, duration.as_millis(), max_time_ms);
    }
}

#[test]
fn test_edge_cases() {
    let fixtures_json = std::fs::read_to_string("tests/fixtures/transformation_samples.json")
        .expect("Failed to load test fixtures");
    
    let fixtures: serde_json::Value = serde_json::from_str(&fixtures_json)
        .expect("Failed to parse test fixtures");
    
    let edge_cases = fixtures["edge_cases"].as_array()
        .expect("edge_cases should be an array");
    
    for edge_case in edge_cases {
        let name = edge_case["name"].as_str().unwrap();
        let input = edge_case["input"].as_str().unwrap();
        let expected = edge_case["expected"].as_str().unwrap();
        
        let entities: Vec<PIIEntity> = if let Some(entities_array) = edge_case["entities"].as_array() {
            entities_array.iter().map(|entity| {
                let pii_type_str = entity["pii_type"].as_str().unwrap();
                let pii_type = PIIType::from_str(pii_type_str)
                    .unwrap_or_else(|| PIIType::Other);
                
                PIIEntity::new(
                    pii_type,
                    entity["start"].as_u64().unwrap() as usize,
                    entity["end"].as_u64().unwrap() as usize,
                    entity["confidence"].as_f64().unwrap(),
                    input[entity["start"].as_u64().unwrap() as usize..entity["end"].as_u64().unwrap() as usize].to_string(),
                )
            }).collect()
        } else {
            vec![]
        };
        
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        
        let skip_exact = edge_case["skip_exact_match"].as_bool().unwrap_or(false);
        
        let result = engine.transform_text(input, &entities);
        
        match result {
            Ok(transformed) => {
                if !skip_exact {
                    assert_eq!(transformed, expected, "Edge case '{}' failed", name);
                } else {
                    // Just check that transformation occurred
                    if !entities.is_empty() {
                        assert_ne!(transformed, input, "Edge case '{}' should have transformed text", name);
                    }
                }
            }
            Err(e) => {
                panic!("Edge case '{}' failed with error: {}", name, e);
            }
        }
    }
}

fn create_config_for_mode(mode: &str) -> TransformationConfig {
    let mut config = TransformationConfig::default();
    
    match mode {
        "REDACT_SAME_LENGTH" => {
            config.set_config(
                PIIType::Email,
                PIITransformationConfig {
                    mode: TransformationMode::RedactSameLength,
                    params: TransformationParams::RedactSameLength {
                        char: "*".to_string(),
                    },
                },
            );
        }
        "MASK_FIRST_LAST" => {
            config.set_config(
                PIIType::Phone,
                PIITransformationConfig {
                    mode: TransformationMode::MaskFirstLast,
                    params: TransformationParams::MaskFirstLast {
                        first: 3,
                        last: 4,
                        mask_char: "*".to_string(),
                    },
                },
            );
            config.set_config(
                PIIType::CreditCard,
                PIITransformationConfig {
                    mode: TransformationMode::MaskFirstLast,
                    params: TransformationParams::MaskFirstLast {
                        first: 4,
                        last: 4,
                        mask_char: "*".to_string(),
                    },
                },
            );
        }
        "REDACT_FIXED_LENGTH" => {
            config.set_config(
                PIIType::SSN,
                PIITransformationConfig {
                    mode: TransformationMode::RedactFixedLength,
                    params: TransformationParams::RedactFixedLength {
                        char: "*".to_string(),
                        length: 11,
                    },
                },
            );
        }
        "HASH_SUBSTITUTION" => {
            config.set_config(
                PIIType::APIKey,
                PIITransformationConfig {
                    mode: TransformationMode::HashSubstitution,
                    params: TransformationParams::HashSubstitution {
                        algorithm: "sha256".to_string(),
                        prefix: "HASH_".to_string(),
                    },
                },
            );
        }
        "CUSTOM_PATTERN" => {
            config.set_config(
                PIIType::SSN,
                PIITransformationConfig {
                    mode: TransformationMode::CustomPattern,
                    params: TransformationParams::CustomPattern {
                        pattern: r"\d{3}-\d{2}-\d{4}".to_string(),
                        replacement: "***-**-****".to_string(),
                    },
                },
            );
        }
        "DATE_PERTURBATION" => {
            config.set_config(
                PIIType::Date,
                PIITransformationConfig {
                    mode: TransformationMode::DatePerturbation,
                    params: TransformationParams::DatePerturbation {
                        preserve_year: true,
                        max_days: 30,
                    },
                },
            );
        }
        "LEAVE_ALONE" => {
            // Default config already handles this
        }
        "MIXED" => {
            // Use default config which has different modes for different types
        }
        _ => {
            // Use default config
        }
    }
    
    config
}

fn is_deterministic_mode(mode: &str) -> bool {
    matches!(mode, "REDACT_SAME_LENGTH" | "REDACT_FIXED_LENGTH" | "MASK_FIRST_LAST" | "CUSTOM_PATTERN" | "LEAVE_ALONE")
}
