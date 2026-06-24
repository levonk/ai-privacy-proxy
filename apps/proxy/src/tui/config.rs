use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuiConfig {
    pub refresh_rate_ms: u64,
    pub enable_colors: bool,
    pub enable_mouse: bool,
    pub max_history_size: usize,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            refresh_rate_ms: 1000,
            enable_colors: true,
            enable_mouse: false,
            max_history_size: 1000,
        }
    }
}
