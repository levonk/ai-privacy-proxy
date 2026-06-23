use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Model configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// Path to the model directory
    pub model_path: PathBuf,
    
    /// Model repository ID on HuggingFace
    pub repo_id: String,
    
    /// Maximum sequence length for the model
    pub max_seq_length: usize,
    
    /// Batch size for inference
    pub batch_size: usize,
    
    /// Whether to use half precision (FP16)
    pub use_half_precision: bool,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            model_path: PathBuf::from("./models/privacy-filter"),
            repo_id: "openai/privacy-filter".to_string(),
            max_seq_length: 512,
            batch_size: 32,
            use_half_precision: false,
        }
    }
}

impl ModelConfig {
    /// Load from YAML file
    pub fn from_yaml(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    /// Save to YAML file
    pub fn to_yaml(&self, path: &PathBuf) -> Result<()> {
        let content = serde_yaml::to_string(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ModelConfig::default();
        assert_eq!(config.max_seq_length, 512);
        assert_eq!(config.batch_size, 32);
    }
}
