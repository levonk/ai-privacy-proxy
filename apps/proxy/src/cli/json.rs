use anyhow::Result;
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct JsonOutput {
    pub success: bool,
    pub data: JsonData,
    pub error: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct JsonData {
    pub pii_entities: Vec<JsonEntity>,
    pub transformed_text: Option<String>,
    pub statistics: Option<JsonStats>,
}

#[derive(Serialize, Debug)]
pub struct JsonEntity {
    pub entity_type: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub confidence: f64,
}

#[derive(Serialize, Debug)]
pub struct JsonStats {
    pub total_entities: usize,
    pub by_type: std::collections::HashMap<String, usize>,
}

pub fn format_json(data: JsonOutput) -> Result<String> {
    Ok(serde_json::to_string_pretty(&data)?)
}
