use crate::exception::types::{ExceptionMatch, PIITypeException};
use regex::{Regex, RegexBuilder};
use std::collections::HashMap;

/// PII-type exception manager
pub struct PIITypeExceptionManager {
    /// PII-type specific exceptions
    exceptions: HashMap<String, PIITypeException>,
    /// Compiled regex patterns per PII type
    patterns: HashMap<String, Vec<Regex>>,
}

impl PIITypeExceptionManager {
    /// Create a new PII-type exception manager
    pub fn new() -> Self {
        Self {
            exceptions: HashMap::new(),
            patterns: HashMap::new(),
        }
    }

    /// Add a PII-type exception
    pub fn add_exception(&mut self, exception: PIITypeException) -> Result<(), regex::Error> {
        let mut compiled_patterns = Vec::new();
        
        for pattern in &exception.patterns {
            let regex = RegexBuilder::new(pattern)
                .case_insensitive(true)
                .build()?;
            compiled_patterns.push(regex);
        }
        
        self.patterns.insert(exception.pii_type.clone(), compiled_patterns);
        self.exceptions.insert(exception.id.clone(), exception);
        
        Ok(())
    }

    /// Remove an exception by ID
    pub fn remove_exception(&mut self, id: &str) -> bool {
        if let Some(exception) = self.exceptions.remove(id) {
            self.patterns.remove(&exception.pii_type);
            true
        } else {
            false
        }
    }

    /// Match text against exceptions for a specific PII type
    pub fn match_pii_type(&self, text: &str, pii_type: &str) -> Vec<ExceptionMatch> {
        let mut matches = Vec::new();
        
        if let Some(patterns) = self.patterns.get(pii_type) {
            for regex in patterns {
                for mat in regex.find_iter(text) {
                    // Find the exception that owns this pattern
                    if let Some(exception) = self.exceptions.values()
                        .find(|e| &e.pii_type == pii_type)
                    {
                        matches.push(ExceptionMatch {
                            exception_id: exception.id.clone(),
                            matched_text: mat.as_str().to_string(),
                            start: mat.start(),
                            end: mat.end(),
                            priority: exception.priority,
                        });
                    }
                }
            }
        }
        
        // Sort by start position, then by priority
        matches.sort_by(|a, b| {
            a.start.cmp(&b.start).then_with(|| b.priority.cmp(&a.priority))
        });
        
        matches
    }

    /// Match text against all PII-type exceptions
    pub fn match_all(&self, text: &str) -> Vec<ExceptionMatch> {
        let mut matches = Vec::new();
        
        for pii_type in self.patterns.keys() {
            matches.extend(self.match_pii_type(text, pii_type));
        }
        
        // Sort by start position, then by priority
        matches.sort_by(|a, b| {
            a.start.cmp(&b.start).then_with(|| b.priority.cmp(&a.priority))
        });
        
        matches
    }

    /// Get all PII types with exceptions
    pub fn pii_types(&self) -> Vec<String> {
        self.patterns.keys().cloned().collect()
    }

    /// Get exception by ID
    pub fn get_exception(&self, id: &str) -> Option<&PIITypeException> {
        self.exceptions.get(id)
    }

    /// Get exceptions for a specific PII type
    pub fn get_exceptions_for_type(&self, pii_type: &str) -> Vec<&PIITypeException> {
        self.exceptions.values()
            .filter(|e| &e.pii_type == pii_type)
            .collect()
    }

    /// Clear all exceptions
    pub fn clear(&mut self) {
        self.exceptions.clear();
        self.patterns.clear();
    }

    /// Get the number of exceptions
    pub fn exception_count(&self) -> usize {
        self.exceptions.len()
    }
}

impl Default for PIITypeExceptionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_exception() {
        let mut manager = PIITypeExceptionManager::new();
        let exception = PIITypeException {
            id: "test_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest@example\.com\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
        };
        
        assert!(manager.add_exception(exception).is_ok());
        assert_eq!(manager.exception_count(), 1);
    }

    #[test]
    fn test_match_pii_type() {
        let mut manager = PIITypeExceptionManager::new();
        let exception = PIITypeException {
            id: "email_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\b[A-Za-z0-9._%+-]+@example\.com\b".to_string()],
            description: "Example.com email exception".to_string(),
            priority: 10,
        };
        
        manager.add_exception(exception).unwrap();
        
        let text = "Contact test@example.com but not other@test.org";
        let matches = manager.match_pii_type(text, "email");
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].matched_text, "test@example.com");
    }

    #[test]
    fn test_match_all() {
        let mut manager = PIITypeExceptionManager::new();
        
        let email_exception = PIITypeException {
            id: "email_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\b[A-Za-z0-9._%+-]+@example\.com\b".to_string()],
            description: "Email exception".to_string(),
            priority: 10,
        };
        
        let phone_exception = PIITypeException {
            id: "phone_exception".to_string(),
            pii_type: "phone".to_string(),
            patterns: vec![r"\b555-\d{3}-\d{4}\b".to_string()],
            description: "Phone exception".to_string(),
            priority: 5,
        };
        
        manager.add_exception(email_exception).unwrap();
        manager.add_exception(phone_exception).unwrap();
        
        let text = "Email: test@example.com, Phone: 555-123-4567";
        let matches = manager.match_all(text);
        
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_remove_exception() {
        let mut manager = PIITypeExceptionManager::new();
        let exception = PIITypeException {
            id: "test_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest@example\.com\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
        };
        
        manager.add_exception(exception).unwrap();
        assert_eq!(manager.exception_count(), 1);
        
        assert!(manager.remove_exception("test_exception"));
        assert_eq!(manager.exception_count(), 0);
    }

    #[test]
    fn test_get_exceptions_for_type() {
        let mut manager = PIITypeExceptionManager::new();
        
        let exception1 = PIITypeException {
            id: "email_exception1".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest1@example\.com\b".to_string()],
            description: "Email exception 1".to_string(),
            priority: 10,
        };
        
        let exception2 = PIITypeException {
            id: "email_exception2".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest2@example\.com\b".to_string()],
            description: "Email exception 2".to_string(),
            priority: 5,
        };
        
        manager.add_exception(exception1).unwrap();
        manager.add_exception(exception2).unwrap();
        
        let email_exceptions = manager.get_exceptions_for_type("email");
        assert_eq!(email_exceptions.len(), 2);
    }
}
