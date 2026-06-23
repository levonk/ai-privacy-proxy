use anyhow::Result;

pub struct PrettyOutput {
    pub pii_entities: Vec<PrettyEntity>,
    pub transformed_text: Option<String>,
    pub statistics: Option<PrettyStats>,
}

pub struct PrettyEntity {
    pub entity_type: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub confidence: f64,
}

pub struct PrettyStats {
    pub total_entities: usize,
    pub by_type: Vec<(String, usize)>,
}

pub fn format_pretty(data: PrettyOutput) -> Result<String> {
    let mut output = String::new();
    
    output.push_str("PII Detection Results\n");
    output.push_str("=====================\n\n");
    
    if !data.pii_entities.is_empty() {
        output.push_str("Detected Entities:\n");
        for (i, entity) in data.pii_entities.iter().enumerate() {
            output.push_str(&format!("  {}. {} (confidence: {:.2}%)\n", 
                i + 1, 
                entity.entity_type, 
                entity.confidence * 100.0
            ));
            output.push_str(&format!("     Text: \"{}\"\n", entity.text));
            output.push_str(&format!("     Position: {}-{}\n\n", entity.start, entity.end));
        }
    } else {
        output.push_str("No PII detected.\n\n");
    }
    
    if let Some(stats) = data.statistics {
        output.push_str("Statistics:\n");
        output.push_str(&format!("  Total entities: {}\n", stats.total_entities));
        output.push_str("  By type:\n");
        for (entity_type, count) in stats.by_type {
            output.push_str(&format!("    - {}: {}\n", entity_type, count));
        }
        output.push_str("\n");
    }
    
    if let Some(transformed) = data.transformed_text {
        output.push_str("Transformed Text:\n");
        output.push_str(&format!("  \"{}\"\n", transformed));
    }
    
    Ok(output)
}
