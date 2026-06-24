use crate::detection::result::DetectionResult;
use crate::toon::{ToonConfig, ToonFormatter};
use anyhow::Result;

/// Format detection result as TOON for CLI output
pub fn format_toon(result: DetectionResult, config: Option<ToonConfig>) -> Result<String> {
    let formatter = match config {
        Some(cfg) => ToonFormatter::with_config(cfg),
        None => ToonFormatter::new(),
    };

    formatter.format(result)
}

/// Format detection result as compact TOON for CLI output
pub fn format_toon_compact(result: DetectionResult) -> Result<String> {
    let formatter = ToonFormatter::with_config(ToonConfig::compact());
    formatter.format(result)
}

/// Format detection result as pretty TOON for CLI output
pub fn format_toon_pretty(result: DetectionResult) -> Result<String> {
    let formatter = ToonFormatter::with_config(ToonConfig::pretty());
    formatter.format(result)
}
