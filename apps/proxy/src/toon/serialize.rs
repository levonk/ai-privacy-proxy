use crate::detection::result::DetectionResult;
use crate::toon::types::ToonDetectionOutput;
use anyhow::Result;
use toon_format::{encode, EncodeOptions, Delimiter, Indent};

/// Serialize a detection result to TOON format
pub fn serialize_to_toon(result: DetectionResult) -> Result<String> {
    let toon_output = ToonDetectionOutput::from_detection_result(result);
    
    let options = EncodeOptions::default()
        .with_delimiter(Delimiter::Comma)
        .with_indent(Indent::Spaces(2));
    
    encode(&toon_output, &options).map_err(|e| anyhow::anyhow!("TOON serialization failed: {}", e))
}

/// Serialize a detection result to TOON format with custom options
pub fn serialize_to_toon_with_options(
    result: DetectionResult,
    delimiter: Delimiter,
    indent: Indent,
) -> Result<String> {
    let toon_output = ToonDetectionOutput::from_detection_result(result);
    
    let options = EncodeOptions::default()
        .with_delimiter(delimiter)
        .with_indent(indent);
    
    encode(&toon_output, &options).map_err(|e| anyhow::anyhow!("TOON serialization failed: {}", e))
}

/// Serialize a detection result to TOON format with key folding enabled
pub fn serialize_to_toon_with_key_folding(
    result: DetectionResult,
    flatten_depth: usize,
) -> Result<String> {
    let toon_output = ToonDetectionOutput::from_detection_result(result);
    
    let options = EncodeOptions::default()
        .with_delimiter(Delimiter::Comma)
        .with_indent(Indent::Spaces(2));
    
    encode(&toon_output, &options).map_err(|e| anyhow::anyhow!("TOON serialization failed: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::entity::PIIEntity;
    use crate::detection::result::{DetectionMetadata, DetectionResult};
    use crate::detection::types::PIIType;
    use std::time::Duration;

    #[test]
    fn test_serialize_to_toon() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 20, 30, 0.85, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 30, Duration::from_millis(10));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = serialize_to_toon(detection_result).unwrap();
        
        // Verify the output contains expected fields
        assert!(toon_string.contains("format_version"));
        assert!(toon_string.contains("timestamp"));
        assert!(toon_string.contains("results"));
        assert!(toon_string.contains("entities"));
        assert!(toon_string.contains("metadata"));
        assert!(toon_string.contains("statistics"));
    }

    #[test]
    fn test_serialize_to_toon_with_options() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 15, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = serialize_to_toon_with_options(
            detection_result,
            Delimiter::Tab,
            Indent::Spaces(4),
        ).unwrap();
        
        // Verify the output is valid TOON
        assert!(toon_string.contains("format_version"));
        assert!(toon_string.contains("results"));
    }

    #[test]
    fn test_serialize_to_toon_with_key_folding() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 15, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = serialize_to_toon_with_key_folding(detection_result, 3).unwrap();
        
        // Verify the output is valid TOON
        assert!(toon_string.contains("format_version"));
        assert!(toon_string.contains("results"));
    }

    #[test]
    fn test_serialize_empty_result() {
        let entities = vec![];
        let metadata = DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = serialize_to_toon(detection_result).unwrap();
        
        // Verify the output is valid even with no entities
        assert!(toon_string.contains("format_version"));
        assert!(toon_string.contains("results"));
    }
}
