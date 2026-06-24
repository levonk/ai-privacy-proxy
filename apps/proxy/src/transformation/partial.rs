use crate::detection::entity::PIIEntity;
use crate::transformation::config::TransformationConfig;
use crate::transformation::modes::TransformationMode;

/// Partial transformation configuration
#[derive(Debug, Clone)]
pub struct PartialTransformConfig {
    /// Which parts to transform (0-based indices)
    pub parts_to_transform: Vec<usize>,
    /// Separator for splitting the entity into parts
    pub separator: String,
    /// Whether to preserve the original separator
    pub preserve_separator: bool,
}

impl Default for PartialTransformConfig {
    fn default() -> Self {
        Self {
            parts_to_transform: vec![1], // Default: transform second part
            separator: "@".to_string(), // Default: email separator
            preserve_separator: true,
        }
    }
}

impl PartialTransformConfig {
    pub fn new(parts_to_transform: Vec<usize>, separator: String, preserve_separator: bool) -> Self {
        Self {
            parts_to_transform,
            separator,
            preserve_separator,
        }
    }

    /// Create email-specific partial transform (transform domain only)
    pub fn email_domain_only() -> Self {
        Self {
            parts_to_transform: vec![1],
            separator: "@".to_string(),
            preserve_separator: true,
        }
    }

    /// Create phone-specific partial transform (transform middle digits)
    pub fn phone_middle_only() -> Self {
        Self {
            parts_to_transform: vec![1],
            separator: "-".to_string(),
            preserve_separator: true,
        }
    }

    /// Create SSN-specific partial transform (transform first two groups)
    pub fn ssn_first_groups() -> Self {
        Self {
            parts_to_transform: vec![0, 1],
            separator: "-".to_string(),
            preserve_separator: true,
        }
    }
}

/// Apply partial transformation to an entity
pub fn apply_partial_transform(
    text: &str,
    entity: &PIIEntity,
    config: &PartialTransformConfig,
    transformation_config: &TransformationConfig,
) -> Result<String, String> {
    // Extract the entity text
    let entity_text = &text[entity.start..entity.end];
    
    // Split the entity into parts
    let parts: Vec<&str> = entity_text.split(&config.separator).collect();
    
    if parts.is_empty() {
        return Ok(entity_text.to_string());
    }
    
    // Transform the specified parts
    let mut transformed_parts = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if config.parts_to_transform.contains(&i) {
            // Apply transformation to this part
            let transformed = transform_part(part, &entity.pii_type, transformation_config)?;
            transformed_parts.push(transformed);
        } else {
            // Keep original part
            transformed_parts.push(part.to_string());
        }
    }
    
    // Rejoin with separator
    let separator = if config.preserve_separator {
        &config.separator
    } else {
        ""
    };
    
    Ok(transformed_parts.join(separator))
}

/// Transform a single part of an entity
fn transform_part(part: &str, pii_type: &crate::detection::types::PIIType, config: &TransformationConfig) -> Result<String, String> {
    let mode = config.get_mode(pii_type);
    let params = config.get_params(pii_type).cloned().unwrap_or_default();
    
    match mode {
        TransformationMode::RedactSameLength => {
            crate::transformation::redact_same_length(part, &params)
        }
        TransformationMode::RedactFixedLength => {
            crate::transformation::redact_fixed_length(part, &params)
        }
        TransformationMode::MaskFirstLast => {
            crate::transformation::mask_first_last(part, &params)
        }
        TransformationMode::HashSubstitution => {
            crate::transformation::hash_substitute(part, &params)
        }
        TransformationMode::ReversibleHash => {
            crate::transformation::reversible_hash_substitute(part, &params)
        }
        _ => {
            // For other modes, use redaction as fallback
            crate::transformation::redact_same_length(part, &params)
        }
    }
}

/// Character-level partial transformation
#[derive(Debug, Clone)]
pub struct CharLevelPartialConfig {
    /// Character positions to transform (0-based indices)
    pub positions: Vec<usize>,
    /// Transformation to apply to characters
    pub char_transform: CharTransform,
}

/// Character transformation options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CharTransform {
    /// Replace with asterisk
    Asterisk,
    /// Replace with X
    X,
    /// Replace with hash
    Hash,
    /// Remove character
    Remove,
}

impl Default for CharLevelPartialConfig {
    fn default() -> Self {
        Self {
            positions: vec![],
            char_transform: CharTransform::Asterisk,
        }
    }
}

impl CharLevelPartialConfig {
    pub fn new(positions: Vec<usize>, char_transform: CharTransform) -> Self {
        Self {
            positions,
            char_transform,
        }
    }

    /// Transform first N characters
    pub fn first_n(n: usize, char_transform: CharTransform) -> Self {
        Self {
            positions: (0..n).collect(),
            char_transform,
        }
    }

    /// Transform last N characters
    pub fn last_n(text: &str, n: usize, char_transform: CharTransform) -> Self {
        let start = text.len().saturating_sub(n);
        Self {
            positions: (start..text.len()).collect(),
            char_transform,
        }
    }

    /// Transform middle characters (preserve first and last)
    pub fn middle_only(text: &str, char_transform: CharTransform) -> Self {
        if text.len() <= 2 {
            return Self::default();
        }
        
        let positions: Vec<usize> = (1..text.len() - 1).collect();
        Self {
            positions,
            char_transform,
        }
    }
}

/// Apply character-level partial transformation
pub fn apply_char_level_transform(text: &str, config: &CharLevelPartialConfig) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    
    if config.char_transform == CharTransform::Remove {
        // For remove, filter out the specified positions
        let positions_set: std::collections::HashSet<usize> = config.positions.iter().cloned().collect();
        chars = chars.into_iter()
            .enumerate()
            .filter(|(i, _)| !positions_set.contains(i))
            .map(|(_, c)| c)
            .collect();
    } else {
        // For other transformations, replace characters at specified positions
        for &pos in &config.positions {
            if pos < chars.len() {
                chars[pos] = match config.char_transform {
                    CharTransform::Asterisk => '*',
                    CharTransform::X => 'X',
                    CharTransform::Hash => '#',
                    CharTransform::Remove => unreachable!(), // Handled above
                };
            }
        }
    }
    
    chars.into_iter().collect()
}

/// Range-based partial transformation
#[derive(Debug, Clone)]
pub struct RangePartialConfig {
    /// Ranges to transform (start, end) - end is exclusive
    pub ranges: Vec<(usize, usize)>,
    /// Transformation to apply
    pub transform: RangeTransform,
}

/// Range transformation options
#[derive(Debug, Clone)]
pub enum RangeTransform {
    /// Replace with fixed string
    Fixed(String),
    /// Replace with hash
    Hash,
    /// Remove range
    Remove,
}

impl Default for RangePartialConfig {
    fn default() -> Self {
        Self {
            ranges: vec![],
            transform: RangeTransform::Hash,
        }
    }
}

impl RangePartialConfig {
    pub fn new(ranges: Vec<(usize, usize)>, transform: RangeTransform) -> Self {
        Self { ranges, transform }
    }

    /// Transform middle range
    pub fn middle_range(text: &str, transform: RangeTransform) -> Self {
        let len = text.len();
        if len <= 2 {
            return Self::default();
        }
        
        let ranges = vec![(1, len - 1)];
        Self { ranges, transform }
    }
}

/// Apply range-based partial transformation
pub fn apply_range_transform(text: &str, config: &RangePartialConfig) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut result = text.to_string();
    
    // Sort ranges by start position (descending) to avoid offset issues
    let mut sorted_ranges = config.ranges.clone();
    sorted_ranges.sort_by(|a, b| b.0.cmp(&a.0));
    
    for (start, end) in sorted_ranges {
        if start >= end || end > bytes.len() {
            continue;
        }
        
        let replacement = match &config.transform {
            RangeTransform::Fixed(s) => s.clone(),
            RangeTransform::Hash => "*".repeat(end - start),
            RangeTransform::Remove => String::new(),
        };
        
        result.replace_range(start..end, &replacement);
    }
    
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_partial_transform_config_default() {
        let config = PartialTransformConfig::default();
        assert_eq!(config.parts_to_transform, vec![1]);
        assert_eq!(config.separator, "@");
    }

    #[test]
    fn test_partial_transform_email_domain() {
        let config = PartialTransformConfig::email_domain_only();
        let transformation_config = TransformationConfig::default();
        
        let entity = PIIEntity::new(PIIType::Email, 0, 16, 0.95, "test@example.com".to_string());
        let text = "Contact: test@example.com";
        
        let result = apply_partial_transform(text, &entity, &config, &transformation_config).unwrap();
        assert!(result.contains("test@"));
        assert!(!result.contains("example.com"));
    }

    #[test]
    fn test_partial_transform_phone_middle() {
        let config = PartialTransformConfig::phone_middle_only();
        let transformation_config = TransformationConfig::default();
        
        let entity = PIIEntity::new(PIIType::Phone, 0, 12, 0.95, "555-123-4567".to_string());
        let text = "Phone: 555-123-4567";
        
        let result = apply_partial_transform(text, &entity, &config, &transformation_config).unwrap();
        // The middle part should be transformed, first and last preserved
        assert!(result.contains("555-"));
        // The middle should be redacted
        assert!(!result.contains("123"));
        // Check that the result is different from original
        assert_ne!(result, text);
    }

    #[test]
    fn test_char_level_partial_first_n() {
        let config = CharLevelPartialConfig::first_n(3, CharTransform::Asterisk);
        let result = apply_char_level_transform("hello", &config);
        assert_eq!(result, "***lo");
    }

    #[test]
    fn test_char_level_partial_last_n() {
        let config = CharLevelPartialConfig::last_n("hello", 2, CharTransform::X);
        let result = apply_char_level_transform("hello", &config);
        assert_eq!(result, "helXX");
    }

    #[test]
    fn test_char_level_partial_middle() {
        let config = CharLevelPartialConfig::middle_only("hello", CharTransform::Hash);
        let result = apply_char_level_transform("hello", &config);
        assert_eq!(result, "h###o");
    }

    #[test]
    fn test_char_level_partial_remove() {
        let config = CharLevelPartialConfig::first_n(2, CharTransform::Remove);
        let result = apply_char_level_transform("hello", &config);
        assert_eq!(result, "llo");
    }

    #[test]
    fn test_range_partial_middle() {
        let config = RangePartialConfig::middle_range("hello", RangeTransform::Hash);
        let result = apply_range_transform("hello", &config).unwrap();
        assert_eq!(result, "h***o");
    }

    #[test]
    fn test_range_partial_fixed() {
        let config = RangePartialConfig::new(
            vec![(1, 4)],
            RangeTransform::Fixed("XXX".to_string()),
        );
        let result = apply_range_transform("hello", &config).unwrap();
        assert_eq!(result, "hXXXo");
    }

    #[test]
    fn test_range_partial_remove() {
        let config = RangePartialConfig::new(
            vec![(1, 4)],
            RangeTransform::Remove,
        );
        let result = apply_range_transform("hello", &config).unwrap();
        assert_eq!(result, "ho");
    }

    #[test]
    fn test_partial_transform_ssn_first_groups() {
        let config = PartialTransformConfig::ssn_first_groups();
        let transformation_config = TransformationConfig::default();
        
        let entity = PIIEntity::new(PIIType::SSN, 0, 11, 0.95, "123-45-6789".to_string());
        let text = "SSN: 123-45-6789";
        
        let result = apply_partial_transform(text, &entity, &config, &transformation_config).unwrap();
        // The first two groups should be transformed
        assert!(!result.contains("123"));
        assert!(!result.contains("45"));
        // Check that the result is different from original
        assert_ne!(result, text);
    }
}
