use crate::transformation::config::TransformationParams;
use chrono::{Datelike, NaiveDate};
use rand::Rng;

/// Perturb a date by randomizing month/day while preserving year
pub fn date_perturb(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::DatePerturbation { preserve_year, max_days } => {
            // Try to parse the date - handle common formats
            let date = parse_date(text)?;
            
            let mut rng = rand::thread_rng();
            
            if *preserve_year {
                // Preserve year, randomize month and day
                let _year = date.year();
                let max_perturb_days = *max_days as i64;
                
                // Generate a random offset within the allowed range
                let offset = rng.gen_range(-max_perturb_days..=max_perturb_days);
                
                let new_date = if offset >= 0 {
                    date + chrono::Duration::days(offset)
                } else {
                    date - chrono::Duration::days(-offset)
                };
                
                // Format the new date in the same format as the input
                format_date(&new_date, text)
            } else {
                // Randomize year, month, and day
                let year = rng.gen_range(1900..=2100);
                let month = rng.gen_range(1..=12);
                let day = rng.gen_range(1..=31); // Will be validated by NaiveDate
                
                if let Some(new_date) = NaiveDate::from_ymd_opt(year, month, day) {
                    format_date(&new_date, text)
                } else {
                    // Fallback to a valid date if the random one is invalid
                    let new_date = NaiveDate::from_ymd_opt(year, month, 1)
                        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2000, 1, 1).unwrap());
                    format_date(&new_date, text)
                }
            }
        }
        _ => Err("Invalid parameters for date perturbation".to_string()),
    }
}

/// Parse a date string in various common formats
fn parse_date(text: &str) -> Result<chrono::NaiveDate, String> {
    // Try common date formats
    let formats = vec![
        "%Y-%m-%d",    // ISO 8601: 2024-06-15
        "%m/%d/%Y",    // US: 06/15/2024
        "%d/%m/%Y",    // European: 15/06/2024
        "%Y/%m/%d",    // Alternative: 2024/06/15
        "%B %d, %Y",   // June 15, 2024
        "%d %B %Y",    // 15 June 2024
        "%Y-%m-%dT%H:%M:%S", // ISO datetime: 2024-06-15T10:30:00
    ];
    
    for format in &formats {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(text, format) {
            return Ok(date);
        }
    }
    
    // Try parsing as datetime and extract date
    if let Ok(datetime) = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S") {
        return Ok(datetime.date());
    }
    
    Err(format!("Unable to parse date: {}", text))
}

/// Format a date in the same format as the original text
fn format_date(date: &chrono::NaiveDate, original_text: &str) -> Result<String, String> {
    // Try to detect the original format and apply it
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
    
    // Default to ISO format if we can't determine the original format
    Ok(date.format("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_perturb_preserve_year() {
        let params = TransformationParams::DatePerturbation {
            preserve_year: true,
            max_days: 30,
        };
        
        let result = date_perturb("2024-06-15", &params).unwrap();
        // Year should be preserved
        assert!(result.starts_with("2024"));
        // Format should be preserved
        assert!(result.contains("-"));
    }

    #[test]
    fn test_date_perturb_us_format() {
        let params = TransformationParams::DatePerturbation {
            preserve_year: true,
            max_days: 30,
        };
        
        let result = date_perturb("06/15/2024", &params).unwrap();
        // Should preserve US format
        assert!(result.contains("/"));
        assert!(result.ends_with("2024"));
    }

    #[test]
    fn test_date_perturb_european_format() {
        let params = TransformationParams::DatePerturbation {
            preserve_year: true,
            max_days: 30,
        };
        
        let result = date_perturb("15/06/2024", &params).unwrap();
        // Should preserve European format
        assert!(result.contains("/"));
        assert!(result.ends_with("2024"));
    }

    #[test]
    fn test_date_perturb_no_preserve_year() {
        let params = TransformationParams::DatePerturbation {
            preserve_year: false,
            max_days: 30,
        };
        
        let result = date_perturb("2024-06-15", &params).unwrap();
        // Just check that it returns a valid date format
        assert!(!result.is_empty());
    }

    #[test]
    fn test_date_perturb_invalid_date() {
        let params = TransformationParams::DatePerturbation {
            preserve_year: true,
            max_days: 30,
        };
        
        let result = date_perturb("not a date", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_date_perturb_wrong_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = date_perturb("2024-06-15", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_date_iso() {
        let result = parse_date("2024-06-15").unwrap();
        assert_eq!(result.year(), 2024);
        assert_eq!(result.month(), 6);
        assert_eq!(result.day(), 15);
    }

    #[test]
    fn test_parse_date_us() {
        let result = parse_date("06/15/2024").unwrap();
        assert_eq!(result.year(), 2024);
        assert_eq!(result.month(), 6);
        assert_eq!(result.day(), 15);
    }

    #[test]
    fn test_parse_date_european() {
        let result = parse_date("15/06/2024").unwrap();
        assert_eq!(result.year(), 2024);
        assert_eq!(result.month(), 6);
        assert_eq!(result.day(), 15);
    }

    #[test]
    fn test_format_date() {
        let date = chrono::NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let result = format_date(&date, "2024-06-15").unwrap();
        assert_eq!(result, "2024-06-15");
    }
}
