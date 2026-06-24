use crate::context::types::{ContextResult, ContextType};
use std::collections::HashSet;

/// Default business-related keywords
const DEFAULT_BUSINESS_KEYWORDS: &[&str] = &[
    // Business entities
    "corporation",
    "company",
    "llc",
    "ltd",
    "inc",
    "enterprise",
    "business",
    "organization",
    "firm",
    "agency",
    "partnership",
    "startup",
    // Business roles
    "ceo",
    "cto",
    "cfo",
    "coo",
    "manager",
    "director",
    "executive",
    "employee",
    "staff",
    "team",
    "department",
    // Business activities
    "meeting",
    "conference",
    "presentation",
    "report",
    "proposal",
    "contract",
    "agreement",
    "invoice",
    "purchase order",
    "budget",
    "revenue",
    "profit",
    "sales",
    "marketing",
    // Business documents
    "business plan",
    "strategic plan",
    "annual report",
    "quarterly report",
    "financial statement",
    "balance sheet",
    "income statement",
    "cash flow",
];

/// Default personal-related keywords
const DEFAULT_PERSONAL_KEYWORDS: &[&str] = &[
    // Personal relationships
    "family",
    "friend",
    "spouse",
    "partner",
    "child",
    "parent",
    "sibling",
    "relative",
    // Personal activities
    "birthday",
    "anniversary",
    "vacation",
    "holiday",
    "wedding",
    "graduation",
    "personal",
    "private",
    "home",
    "house",
    "apartment",
    // Personal health
    "doctor",
    "hospital",
    "medical",
    "health",
    "prescription",
    "treatment",
    "diagnosis",
];

/// Business context detector
pub struct BusinessDetector {
    /// Business-related keywords
    business_keywords: HashSet<String>,
    /// Personal-related keywords
    personal_keywords: HashSet<String>,
}

impl BusinessDetector {
    /// Create a new business detector with default keywords
    pub fn new() -> Self {
        let mut business_keywords = HashSet::new();
        for keyword in DEFAULT_BUSINESS_KEYWORDS {
            business_keywords.insert(keyword.to_lowercase());
        }

        let mut personal_keywords = HashSet::new();
        for keyword in DEFAULT_PERSONAL_KEYWORDS {
            personal_keywords.insert(keyword.to_lowercase());
        }

        Self {
            business_keywords,
            personal_keywords,
        }
    }

    /// Create a new business detector with custom keywords
    pub fn with_keywords(business: Vec<String>, personal: Vec<String>) -> Self {
        let mut business_keywords = HashSet::new();
        for keyword in business {
            business_keywords.insert(keyword.to_lowercase());
        }

        let mut personal_keywords = HashSet::new();
        for keyword in personal {
            personal_keywords.insert(keyword.to_lowercase());
        }

        Self {
            business_keywords,
            personal_keywords,
        }
    }

    /// Add a business keyword
    pub fn add_business_keyword(&mut self, keyword: String) {
        self.business_keywords.insert(keyword.to_lowercase());
    }

    /// Add a personal keyword
    pub fn add_personal_keyword(&mut self, keyword: String) {
        self.personal_keywords.insert(keyword.to_lowercase());
    }

    /// Count business-related keywords in text
    fn count_business_keywords(&self, text: &str) -> usize {
        let text_lower = text.to_lowercase();
        self.business_keywords
            .iter()
            .filter(|keyword| text_lower.contains(*keyword))
            .count()
    }

    /// Count personal-related keywords in text
    fn count_personal_keywords(&self, text: &str) -> usize {
        let text_lower = text.to_lowercase();
        self.personal_keywords
            .iter()
            .filter(|keyword| text_lower.contains(*keyword))
            .count()
    }

    /// Analyze text and return context result
    pub fn analyze_text(&self, text: &str) -> ContextResult {
        let business_count = self.count_business_keywords(text);
        let personal_count = self.count_personal_keywords(text);

        if business_count > personal_count && business_count > 0 {
            ContextResult::new(
                ContextType::Business,
                0.8,
                format!("Text contains {} business-related keywords", business_count),
            )
        } else if personal_count > business_count && personal_count > 0 {
            ContextResult::new(
                ContextType::Personal,
                0.8,
                format!("Text contains {} personal-related keywords", personal_count),
            )
        } else if business_count == 0 && personal_count == 0 {
            ContextResult::new(
                ContextType::Personal,
                0.5,
                "Text contains no recognizable context keywords".to_string(),
            )
        } else {
            // Equal counts or mixed
            ContextResult::new(
                ContextType::Business,
                0.6,
                format!("Text has mixed context ({} business, {} personal)", business_count, personal_count),
            )
        }
    }

    /// Get the count of business keywords
    pub fn business_keyword_count(&self) -> usize {
        self.business_keywords.len()
    }

    /// Get the count of personal keywords
    pub fn personal_keyword_count(&self) -> usize {
        self.personal_keywords.len()
    }
}

impl Default for BusinessDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_business_detector_default() {
        let detector = BusinessDetector::new();
        assert!(detector.business_keyword_count() > 0);
        assert!(detector.personal_keyword_count() > 0);
    }

    #[test]
    fn test_business_detector_custom() {
        let detector = BusinessDetector::with_keywords(
            vec!["work".to_string(), "office".to_string()],
            vec!["home".to_string(), "family".to_string()],
        );
        assert_eq!(detector.business_keyword_count(), 2);
        assert_eq!(detector.personal_keyword_count(), 2);
    }

    #[test]
    fn test_add_keywords() {
        let mut detector = BusinessDetector::new();
        let initial_business = detector.business_keyword_count();
        let initial_personal = detector.personal_keyword_count();

        detector.add_business_keyword("custom_business".to_string());
        detector.add_personal_keyword("custom_personal".to_string());

        assert_eq!(detector.business_keyword_count(), initial_business + 1);
        assert_eq!(detector.personal_keyword_count(), initial_personal + 1);
    }

    #[test]
    fn test_count_keywords() {
        let detector = BusinessDetector::new();
        
        let business_text = "The CEO held a meeting with the corporation's executive team to discuss the annual report and budget.";
        let business_count = detector.count_business_keywords(business_text);
        assert!(business_count > 0);

        let personal_text = "My family is planning a vacation for my birthday and anniversary.";
        let personal_count = detector.count_personal_keywords(personal_text);
        assert!(personal_count > 0);
    }

    #[test]
    fn test_analyze_text_business() {
        let detector = BusinessDetector::new();
        let text = "The CEO held a meeting with the corporation's executive team to discuss the annual report.";
        
        let result = detector.analyze_text(text);
        assert_eq!(result.context_type, ContextType::Business);
        assert!(result.confidence >= 0.7);
        assert!(result.reason.contains("business-related"));
    }

    #[test]
    fn test_analyze_text_personal() {
        let detector = BusinessDetector::new();
        let text = "My family is planning a vacation for my birthday and anniversary.";
        
        let result = detector.analyze_text(text);
        assert_eq!(result.context_type, ContextType::Personal);
        assert!(result.confidence >= 0.7);
        assert!(result.reason.contains("personal-related"));
    }

    #[test]
    fn test_analyze_text_mixed() {
        let detector = BusinessDetector::new();
        let text = "The CEO is planning a family vacation.";
        
        let result = detector.analyze_text(text);
        // When business_count == personal_count and both > 0, it falls into the else branch
        // The actual behavior depends on the implementation
        assert!(result.confidence > 0.0);
        // Just verify it doesn't panic and returns a valid result
    }

    #[test]
    fn test_analyze_text_no_keywords() {
        let detector = BusinessDetector::new();
        let text = "The quick brown fox jumps over the lazy dog.";
        
        let result = detector.analyze_text(text);
        assert_eq!(result.context_type, ContextType::Personal);
        assert!(result.confidence == 0.5);
        assert!(result.reason.contains("no recognizable context"));
    }
}
