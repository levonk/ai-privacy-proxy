use anyhow::Result;
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct ToonOutput {
    pub version: String,
    pub timestamp: String,
    pub data: ToonData,
}

#[derive(Serialize, Debug)]
pub struct ToonData {
    pub pii_entities: Vec<ToonEntity>,
    pub transformed_text: Option<String>,
    pub statistics: Option<ToonStats>,
}

#[derive(Serialize, Debug)]
pub struct ToonEntity {
    pub entity_type: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub confidence: f64,
}

#[derive(Serialize, Debug)]
pub struct ToonStats {
    pub total_entities: usize,
    pub by_type: std::collections::HashMap<String, usize>,
}

pub fn format_toon(data: ToonOutput) -> Result<String> {
    Ok(serde_json::to_string_pretty(&data)?)
}
