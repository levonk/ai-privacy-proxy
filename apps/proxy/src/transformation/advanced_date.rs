use crate::transformation::config::TransformationParams;
use chrono::{Datelike, Duration, NaiveDate};
use rand::Rng;
use std::collections::HashMap;

/// Advanced date perturbation that preserves temporal relationships
pub fn advanced_date_perturb(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::AdvancedDatePerturbation {
            preserve_year,
            max_days,
            preserve_relationships,
        } => {
            // Check if this is a date range
            if let Some(range) = parse_date_range(text) {
                perturb_date_range(&range, *preserve_year, *max_days, *preserve_relationships)
            } else {
                // Single date perturbation with relationship preservation
                perturb_single_date(text, *preserve_year, *max_days)
            }
        }
        _ => Err("Invalid parameters for advanced date perturbation".to_string()),
    }
}

/// Parse a date range string (e.g., "2024-06-15 to 2024-06-20")
fn parse_date_range(text: &str) -> Option<(NaiveDate, NaiveDate)> {
    let range_patterns = vec![
        (" to ", "%Y-%m-%d"),
        (" - ", "%Y-%m-%d"),
        ("–", "%Y-%m-%d"),
        (" to ", "%m/%d/%Y"),
        (" - ", "%m/%d/%Y"),
        ("–", "%m/%d/%Y"),
    ];

    for (separator, format) in &range_patterns {
        if let Some((start_str, end_str)) = text.split_once(separator) {
            if let Ok(start) = NaiveDate::parse_from_str(start_str.trim(), format) {
                if let Ok(end) = NaiveDate::parse_from_str(end_str.trim(), format) {
                    return Some((start, end));
                }
            }
        }
    }

    None
}

/// Perturb a date range while preserving the duration
fn perturb_date_range(
    range: &(NaiveDate, NaiveDate),
    preserve_year: bool,
    max_days: i64,
    preserve_relationships: bool,
) -> Result<String, String> {
    let (start, end) = range;
    let duration = end.signed_duration_since(*start);

    let mut rng = rand::thread_rng();

    if preserve_relationships {
        // Perturb both dates by the same offset to preserve duration
        let offset = rng.gen_range(-max_days..=max_days);
        
        let new_start = if offset >= 0 {
            *start + Duration::days(offset)
        } else {
            *start - Duration::days(-offset)
        };
        
        let new_end = new_start + duration;
        
        // Format both dates
        let start_str = format_date(&new_start, &start.format("%Y-%m-%d").to_string())?;
        let end_str = format_date(&new_end, &end.format("%Y-%m-%d").to_string())?;
        
        Ok(format!("{} to {}", start_str, end_str))
    } else {
        // Perturb each date independently
        let new_start = perturb_single_date_impl(*start, preserve_year, max_days)?;
        let new_end = perturb_single_date_impl(*end, preserve_year, max_days)?;
        
        // Ensure end is after start
        let (final_start, final_end) = if new_end > new_start {
            (new_start, new_end)
        } else {
            (new_end, new_start)
        };
        
        let start_str = format_date(&final_start, &start.format("%Y-%m-%d").to_string())?;
        let end_str = format_date(&final_end, &end.format("%Y-%m-%d").to_string())?;
        
        Ok(format!("{} to {}", start_str, end_str))
    }
}

/// Perturb a single date
fn perturb_single_date(text: &str, preserve_year: bool, max_days: i64) -> Result<String, String> {
    let date = parse_date(text)?;
    let new_date = perturb_single_date_impl(date, preserve_year, max_days)?;
    format_date(&new_date, text)
}

/// Implementation of single date perturbation
fn perturb_single_date_impl(date: NaiveDate, preserve_year: bool, max_days: i64) -> Result<NaiveDate, String> {
    let mut rng = rand::thread_rng();

    if preserve_year {
        let year = date.year();
        let max_perturb_days = max_days;
        
        let offset = rng.gen_range(-max_perturb_days..=max_perturb_days);
        
        let new_date = if offset >= 0 {
            date + Duration::days(offset)
        } else {
            date - Duration::days(-offset)
        };
        
        // Ensure we stay in the same year
        if new_date.year() == year {
            Ok(new_date)
        } else {
            // Fallback to a date within the same year
            let day_of_year = date.ordinal();
            let max_offset = (365 - day_of_year as i64).min(max_days);
            let offset = rng.gen_range(-max_offset..=max_offset);
            let adjusted_date = if offset >= 0 {
                date + Duration::days(offset)
            } else {
                date - Duration::days(-offset)
            };
            Ok(adjusted_date)
        }
    } else {
        let year = rng.gen_range(1900..=2100);
        let month = rng.gen_range(1..=12);
        let day = rng.gen_range(1..=31);
        
        NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| "Invalid date generated".to_string())
    }
}

/// Parse a date string in various common formats
fn parse_date(text: &str) -> Result<chrono::NaiveDate, String> {
    let formats = vec![
        "%Y-%m-%d",
        "%m/%d/%Y",
        "%d/%m/%Y",
        "%Y/%m/%d",
        "%B %d, %Y",
        "%d %B %Y",
        "%Y-%m-%dT%H:%M:%S",
    ];
    
    for format in &formats {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(text, format) {
            return Ok(date);
        }
    }
    
    if let Ok(datetime) = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S") {
        return Ok(datetime.date());
    }
    
    Err(format!("Unable to parse date: {}", text))
}

/// Format a date in the same format as the original text
fn format_date(date: &chrono::NaiveDate, original_text: &str) -> Result<String, String> {
    let formats = vec![
        "%Y-%m-%d",
        "%m/%d/%Y",
        "%d/%m/%Y",
        "%Y/%m/%d",
        "%B %d, %Y",
        "%d %B %Y",
    ];
    
    for format in &formats {
        if chrono::NaiveDate::parse_from_str(original_text, format).is_ok() {
            return Ok(date.format(format).to_string());
        }
    }
    
    Ok(date.format("%Y-%m-%d").to_string())
}

/// Context for preserving temporal relationships across multiple dates
pub struct DateRelationshipContext {
    date_offsets: HashMap<String, i64>,
}

impl DateRelationshipContext {
    pub fn new() -> Self {
        Self {
            date_offsets: HashMap::new(),
        }
    }

    /// Register a date and get its perturbation offset
    pub fn register_date(&mut self, date_id: &str, original_date: NaiveDate, max_days: i64) -> i64 {
        let mut rng = rand::thread_rng();
        let offset = rng.gen_range(-max_days..=max_days);
        self.date_offsets.insert(date_id.to_string(), offset);
        offset
    }

    /// Get the offset for a previously registered date
    pub fn get_offset(&self, date_id: &str) -> Option<i64> {
        self.date_offsets.get(date_id).copied()
    }

    /// Apply the same offset to multiple dates to preserve relationships
    pub fn apply_uniform_offset(&self, dates: &[(String, NaiveDate)]) -> Vec<(String, NaiveDate)> {
        if let Some(&offset) = self.date_offsets.values().next() {
            dates.iter()
                .map(|(id, date)| {
                    let new_date = if offset >= 0 {
                        *date + Duration::days(offset)
                    } else {
                        *date - Duration::days(-offset)
                    };
                    (id.clone(), new_date)
                })
                .collect()
        } else {
            // No offset registered, return original dates
            dates.to_vec()
        }
    }
}

impl Default for DateRelationshipContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_advanced_date_perturb_single() {
        let params = TransformationParams::AdvancedDatePerturbation {
            preserve_year: true,
            max_days: 30,
            preserve_relationships: true,
        };
        
        let result = advanced_date_perturb("2024-06-15", &params).unwrap();
        assert!(result.starts_with("2024"));
    }

    #[test]
    fn test_parse_date_range() {
        let result = parse_date_range("2024-06-15 to 2024-06-20");
        assert!(result.is_some());
        
        let (start, end) = result.unwrap();
        assert_eq!(start.year(), 2024);
        assert_eq!(end.year(), 2024);
    }

    #[test]
    fn test_perturb_date_range_preserve_relationships() {
        let start = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 6, 20).unwrap();
        
        let result = perturb_date_range(&(start, end), true, 30, true).unwrap();
        assert!(result.contains(" to "));
    }

    #[test]
    fn test_perturb_date_range_no_preserve_relationships() {
        let start = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 6, 20).unwrap();
        
        let result = perturb_date_range(&(start, end), true, 30, false).unwrap();
        assert!(result.contains(" to "));
    }

    #[test]
    fn test_date_relationship_context() {
        let mut context = DateRelationshipContext::new();
        let date = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        
        let offset = context.register_date("date1", date, 30);
        assert!(offset >= -30 && offset <= 30);
        
        let retrieved = context.get_offset("date1");
        assert_eq!(retrieved, Some(offset));
    }

    #[test]
    fn test_apply_uniform_offset() {
        let mut context = DateRelationshipContext::new();
        let date1 = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let date2 = NaiveDate::from_ymd_opt(2024, 6, 20).unwrap();
        
        context.register_date("date1", date1, 30);
        
        let dates = vec![
            ("date1".to_string(), date1),
            ("date2".to_string(), date2),
        ];
        
        let result = context.apply_uniform_offset(&dates);
        assert_eq!(result.len(), 2);
        
        // Check that the duration between dates is preserved
        let original_duration = date2.signed_duration_since(date1);
        let new_duration = result[1].1.signed_duration_since(result[0].1);
        assert_eq!(original_duration, new_duration);
    }

    #[test]
    fn test_advanced_date_perturb_range() {
        let params = TransformationParams::AdvancedDatePerturbation {
            preserve_year: true,
            max_days: 30,
            preserve_relationships: true,
        };
        
        let result = advanced_date_perturb("2024-06-15 to 2024-06-20", &params).unwrap();
        assert!(result.contains(" to "));
    }

    #[test]
    fn test_advanced_date_perturb_invalid_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = advanced_date_perturb("2024-06-15", &params);
        assert!(result.is_err());
    }
}
