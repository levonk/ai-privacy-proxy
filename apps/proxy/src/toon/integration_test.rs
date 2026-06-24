use crate::detection::entity::PIIEntity;
use crate::detection::result::{DetectionMetadata, DetectionResult};
use crate::detection::types::PIIType;
use crate::toon::{ToonConfig, ToonFormatter, serialize_to_toon, validate_toon_output};
use std::time::Duration;

#[test]
fn test_full_toon_workflow() {
    // Create a detection result
    let entities = vec![
        PIIEntity::new(PIIType::Email, 0, 19, 0.95, "alice@example.com".to_string()),
        PIIEntity::new(PIIType::Phone, 25, 35, 0.88, "555-123-4567".to_string()),
        PIIEntity::new(PIIType::SSN, 40, 50, 0.92, "123-45-6789".to_string()),
    ];

    let metadata = DetectionMetadata::new("1.0.0".to_string(), 50, Duration::from_millis(15));
    let detection_result = DetectionResult::new(entities, metadata);

    // Serialize to TOON
    let toon_string = serialize_to_toon(detection_result.clone()).expect("Serialization failed");

    // Validate the TOON output
    assert!(validate_toon_output(&toon_string).is_ok(), "TOON validation failed");

    // Verify key fields are present
    assert!(toon_string.contains("format_version"));
    assert!(toon_string.contains("timestamp"));
    assert!(toon_string.contains("results"));
    assert!(toon_string.contains("entities"));
    assert!(toon_string.contains("metadata"));
    assert!(toon_string.contains("statistics"));

    // Verify entity data is present
    assert!(toon_string.contains("EMAIL"));
    assert!(toon_string.contains("PHONE"));
    assert!(toon_string.contains("SSN"));
}

#[test]
fn test_toon_with_different_configs() {
    let entities = vec![
        PIIEntity::new(PIIType::Email, 0, 19, 0.95, "alice@example.com".to_string()),
    ];

    let metadata = DetectionMetadata::new("1.0.0".to_string(), 19, Duration::from_millis(5));
    let detection_result = DetectionResult::new(entities, metadata);

    // Test default config
    let default_formatter = ToonFormatter::new();
    let default_output = default_formatter.format(detection_result.clone()).unwrap();
    assert!(!default_output.is_empty());

    // Test compact config
    let compact_formatter = ToonFormatter::with_config(ToonConfig::compact());
    let compact_output = compact_formatter.format(detection_result.clone()).unwrap();
    assert!(!compact_output.is_empty());

    // Test pretty config
    let pretty_formatter = ToonFormatter::with_config(ToonConfig::pretty());
    let pretty_output = pretty_formatter.format(detection_result).unwrap();
    assert!(!pretty_output.is_empty());

    // Verify compact is shorter than pretty
    assert!(compact_output.len() < pretty_output.len());
}

#[test]
fn test_toon_with_key_folding() {
    let entities = vec![
        PIIEntity::new(PIIType::Email, 0, 19, 0.95, "alice@example.com".to_string()),
    ];

    let metadata = DetectionMetadata::new("1.0.0".to_string(), 19, Duration::from_millis(5));
    let detection_result = DetectionResult::new(entities, metadata);

    // Test with key folding enabled
    let folded_formatter = ToonFormatter::with_config(
        ToonConfig::default().with_key_folding(true).with_flatten_depth(3)
    );
    let folded_output = folded_formatter.format(detection_result.clone()).unwrap();
    assert!(validate_toon_output(&folded_output).is_ok());

    // Test without key folding
    let normal_formatter = ToonFormatter::new();
    let normal_output = normal_formatter.format(detection_result).unwrap();
    assert!(validate_toon_output(&normal_output).is_ok());
}

#[test]
fn test_toon_empty_result() {
    let entities = vec![];
    let metadata = DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(2));
    let detection_result = DetectionResult::new(entities, metadata);

    let toon_string = serialize_to_toon(detection_result).expect("Serialization failed");
    assert!(validate_toon_output(&toon_string).is_ok());

    // Verify empty entities array is handled
    assert!(toon_string.contains("entities[0]"));
}

#[test]
fn test_toon_large_dataset() {
    let entities: Vec<PIIEntity> = (0..100)
        .map(|i| {
            PIIEntity::new(
                PIIType::Email,
                i * 20,
                i * 20 + 19,
                0.9,
                format!("user{}@example.com", i),
            )
        })
        .collect();

    let metadata = DetectionMetadata::new("1.0.0".to_string(), 2000, Duration::from_millis(100));
    let detection_result = DetectionResult::new(entities, metadata);

    let toon_string = serialize_to_toon(detection_result).expect("Serialization failed");
    assert!(validate_toon_output(&toon_string).is_ok());

    // Verify all entities are included
    assert!(toon_string.contains("entities[100]"));
}

#[test]
fn test_toon_roundtrip_validation() {
    let entities = vec![
        PIIEntity::new(PIIType::Email, 0, 19, 0.95, "alice@example.com".to_string()),
        PIIEntity::new(PIIType::Phone, 25, 35, 0.88, "555-123-4567".to_string()),
    ];

    let metadata = DetectionMetadata::new("1.0.0".to_string(), 35, Duration::from_millis(10));
    let detection_result = DetectionResult::new(entities, metadata);

    // Serialize to TOON
    let toon_string = serialize_to_toon(detection_result).expect("Serialization failed");

    // Validate can be decoded back
    assert!(validate_toon_output(&toon_string).is_ok());

    // Verify the output is valid TOON format
    assert!(toon_string.lines().count() > 0);
    assert!(!toon_string.is_empty());
}
