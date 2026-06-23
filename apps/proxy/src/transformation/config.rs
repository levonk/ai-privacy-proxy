use crate::detection::types::PIIType;
use crate::transformation::modes::TransformationMode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Configuration for a specific PII type transformation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PIITransformationConfig {
    /// The transformation mode to apply
    pub mode: TransformationMode,
    /// Mode-specific parameters
    pub params: TransformationParams,
}

/// Parameters for different transformation modes
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "mode", content = "params")]
pub enum TransformationParams {
    /// No parameters needed for LeaveAlone
    LeaveAlone,
    /// Hash substitution parameters
    HashSubstitution {
        /// Hash algorithm to use (e.g., "sha256", "md5")
        #[serde(default = "default_hash_algorithm")]
        algorithm: String,
        /// Prefix for hash placeholders
        #[serde(default = "default_hash_prefix")]
        prefix: String,
    },
    /// Same-length redaction parameters
    RedactSameLength {
        /// Character to use for redaction
        #[serde(default = "default_redaction_char")]
        char: String,
    },
    /// Fixed-length redaction parameters
    RedactFixedLength {
        /// Character to use for redaction
        #[serde(default = "default_redaction_char")]
        char: String,
        /// Fixed length for redaction
        #[serde(default = "default_fixed_length")]
        length: usize,
    },
    /// First/last masking parameters
    MaskFirstLast {
        /// Number of characters to show at the start
        #[serde(default = "default_mask_first")]
        first: usize,
        /// Number of characters to show at the end
        #[serde(default = "default_mask_last")]
        last: usize,
        /// Character to use for masking
        #[serde(default = "default_mask_char")]
        mask_char: String,
    },
    /// Date perturbation parameters
    DatePerturbation {
        /// Whether to preserve the year
        #[serde(default = "default_preserve_year")]
        preserve_year: bool,
        /// Maximum days to perturb
        #[serde(default = "default_max_perturb_days")]
        max_days: u32,
    },
    /// Custom pattern parameters
    CustomPattern {
        /// Regex pattern to match
        pattern: String,
        /// Replacement string (can use regex groups)
        replacement: String,
    },
}

impl Default for TransformationParams {
    fn default() -> Self {
        TransformationParams::LeaveAlone
    }
}

/// Default hash algorithm
fn default_hash_algorithm() -> String {
    "sha256".to_string()
}

/// Default hash prefix
fn default_hash_prefix() -> String {
    "HASH_".to_string()
}

/// Default redaction character
fn default_redaction_char() -> String {
    "*".to_string()
}

/// Default fixed length for redaction
fn default_fixed_length() -> usize {
    8
}

/// Default number of characters to show at start
fn default_mask_first() -> usize {
    2
}

/// Default number of characters to show at end
fn default_mask_last() -> usize {
    2
}

/// Default mask character
fn default_mask_char() -> String {
    "*".to_string()
}

/// Default whether to preserve year in date perturbation
fn default_preserve_year() -> bool {
    true
}

/// Default maximum days to perturb
fn default_max_perturb_days() -> u32 {
    30
}

/// Overall transformation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformationConfig {
    /// Per-PII-type transformation settings
    pub pii_configs: HashMap<PIIType, PIITransformationConfig>,
    /// Default transformation mode for PII types not explicitly configured
    pub default_mode: TransformationMode,
}

impl Default for TransformationConfig {
    fn default() -> Self {
        let mut pii_configs = HashMap::new();
        
        // Set sensible defaults for common PII types
        pii_configs.insert(
            PIIType::Email,
            PIITransformationConfig {
                mode: TransformationMode::RedactSameLength,
                params: TransformationParams::RedactSameLength {
                    char: default_redaction_char(),
                },
            },
        );
        
        pii_configs.insert(
            PIIType::Phone,
            PIITransformationConfig {
                mode: TransformationMode::MaskFirstLast,
                params: TransformationParams::MaskFirstLast {
                    first: 3,
                    last: 4,
                    mask_char: default_mask_char(),
                },
            },
        );
        
        pii_configs.insert(
            PIIType::SSN,
            PIITransformationConfig {
                mode: TransformationMode::RedactFixedLength,
                params: TransformationParams::RedactFixedLength {
                    char: default_redaction_char(),
                    length: 11,
                },
            },
        );
        
        pii_configs.insert(
            PIIType::CreditCard,
            PIITransformationConfig {
                mode: TransformationMode::MaskFirstLast,
                params: TransformationParams::MaskFirstLast {
                    first: 4,
                    last: 4,
                    mask_char: default_mask_char(),
                },
            },
        );
        
        pii_configs.insert(
            PIIType::Date,
            PIITransformationConfig {
                mode: TransformationMode::DatePerturbation,
                params: TransformationParams::DatePerturbation {
                    preserve_year: true,
                    max_days: 30,
                },
            },
        );
        
        TransformationConfig {
            pii_configs,
            default_mode: TransformationMode::RedactSameLength,
        }
    }
}

impl TransformationConfig {
    /// Get the transformation configuration for a specific PII type
    pub fn get_config(&self, pii_type: &PIIType) -> Option<&PIITransformationConfig> {
        self.pii_configs.get(pii_type)
    }
    
    /// Set the transformation configuration for a specific PII type
    pub fn set_config(&mut self, pii_type: PIIType, config: PIITransformationConfig) {
        self.pii_configs.insert(pii_type, config);
    }
    
    /// Get the transformation mode for a specific PII type, falling back to default
    pub fn get_mode(&self, pii_type: &PIIType) -> TransformationMode {
        self.get_config(pii_type)
            .map(|c| c.mode)
            .unwrap_or(self.default_mode)
    }
    
    /// Get the transformation parameters for a specific PII type
    pub fn get_params(&self, pii_type: &PIIType) -> Option<&TransformationParams> {
        self.get_config(pii_type).map(|c| &c.params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = TransformationConfig::default();
        assert_eq!(config.default_mode, TransformationMode::RedactSameLength);
        assert!(config.pii_configs.contains_key(&PIIType::Email));
    }

    #[test]
    fn test_get_config() {
        let config = TransformationConfig::default();
        let email_config = config.get_config(&PIIType::Email);
        assert!(email_config.is_some());
        assert_eq!(email_config.unwrap().mode, TransformationMode::RedactSameLength);
    }

    #[test]
    fn test_get_mode() {
        let config = TransformationConfig::default();
        assert_eq!(config.get_mode(&PIIType::Email), TransformationMode::RedactSameLength);
        assert_eq!(config.get_mode(&PIIType::Other), TransformationMode::RedactSameLength);
    }

    #[test]
    fn test_set_config() {
        let mut config = TransformationConfig::default();
        let new_config = PIITransformationConfig {
            mode: TransformationMode::HashSubstitution,
            params: TransformationParams::HashSubstitution {
                algorithm: "md5".to_string(),
                prefix: "H_".to_string(),
            },
        };
        config.set_config(PIIType::Email, new_config);
        assert_eq!(config.get_mode(&PIIType::Email), TransformationMode::HashSubstitution);
    }

    #[test]
    fn test_transformation_params_defaults() {
        let _params = TransformationParams::HashSubstitution {
            algorithm: String::new(),
            prefix: String::new(),
        };
        // Note: These would use default values if deserialized from JSON without values
        // In Rust code, we need to manually set defaults or use the helper functions
        assert_eq!(default_hash_algorithm(), "sha256");
        assert_eq!(default_redaction_char(), "*");
    }
}
