use crate::exception::types::{ExceptionMatch, GlobalException};
use regex::{Regex, RegexBuilder};
use std::collections::HashMap;

/// Global exception manager
pub struct GlobalExceptionManager {
    /// Global exceptions
    exceptions: HashMap<String, GlobalException>,
    /// Compiled regex patterns
    patterns: Vec<(String, Regex)>,
}

impl GlobalExceptionManager {
    /// Create a new global exception manager
    pub fn new() -> Self {
        Self {
            exceptions: HashMap::new(),
            patterns: Vec::new(),
        }
    }

    /// Add a global exception
    pub fn add_exception(&mut self, exception: GlobalException) -> Result<(), regex::Error> {
        let mut compiled_patterns = Vec::new();
        
        for pattern in &exception.patterns {
            let regex = RegexBuilder::new(pattern)
                .case_insensitive(true)
                .build()?;
            compiled_patterns.push((exception.id.clone(), regex));
        }
        
        self.patterns.extend(compiled_patterns);
        self.exceptions.insert(exception.id.clone(), exception);
        
        Ok(())
    }

    /// Remove an exception by ID
    pub fn remove_exception(&mut self, id: &str) -> bool {
        if self.exceptions.remove(id).is_some() {
            // Rebuild patterns without the removed exception
            self.patterns.retain(|(exception_id, _)| exception_id != id);
            true
        } else {
            false
        }
    }

    /// Match text against all global exceptions
    pub fn match_all(&self, text: &str) -> Vec<ExceptionMatch> {
        let mut matches = Vec::new();
        
        for (exception_id, regex) in &self.patterns {
            if let Some(exception) = self.exceptions.get(exception_id) {
                for mat in regex.find_iter(text) {
                    matches.push(ExceptionMatch {
                        exception_id: exception_id.clone(),
                        matched_text: mat.as_str().to_string(),
                        start: mat.start(),
                        end: mat.end(),
                        priority: exception.priority,
                    });
                }
            }
        }
        
        // Sort by start position, then by priority
        matches.sort_by(|a, b| {
            a.start.cmp(&b.start).then_with(|| b.priority.cmp(&a.priority))
        });
        
        matches
    }

    /// Check if text matches any global exception
    pub fn matches_any(&self, text: &str) -> bool {
        for (_, regex) in &self.patterns {
            if regex.is_match(text) {
                return true;
            }
        }
        false
    }

    /// Get all exception IDs
    pub fn exception_ids(&self) -> Vec<String> {
        self.exceptions.keys().cloned().collect()
    }

    /// Get exception by ID
    pub fn get_exception(&self, id: &str) -> Option<&GlobalException> {
        self.exceptions.get(id)
    }

    /// Get exceptions that apply to all contexts
    pub fn get_all_context_exceptions(&self) -> Vec<&GlobalException> {
        self.exceptions.values()
            .filter(|e| e.apply_to_all_contexts)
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

impl Default for GlobalExceptionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_exception() {
        let mut manager = GlobalExceptionManager::new();
        let exception = GlobalException {
            id: "test_exception".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        assert!(manager.add_exception(exception).is_ok());
        assert_eq!(manager.exception_count(), 1);
    }

    #[test]
    fn test_match_all() {
        let mut manager = GlobalExceptionManager::new();
        let exception = GlobalException {
            id: "company_name".to_string(),
            patterns: vec![r"\bAcme Corp\b".to_string()],
            description: "Company name exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        manager.add_exception(exception).unwrap();
        
        let text = "Welcome to Acme Corp, the best company";
        let matches = manager.match_all(text);
        
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].matched_text, "Acme Corp");
    }

    #[test]
    fn test_multiple_patterns() {
        let mut manager = GlobalExceptionManager::new();
        let exception = GlobalException {
            id: "company_names".to_string(),
            patterns: vec![
                r"\bAcme Corp\b".to_string(),
                r"\bGlobex Inc\b".to_string(),
            ],
            description: "Company names exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        manager.add_exception(exception).unwrap();
        
        let text = "Acme Corp and Globex Inc are partners";
        let matches = manager.match_all(text);
        
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_remove_exception() {
        let mut manager = GlobalExceptionManager::new();
        let exception = GlobalException {
            id: "test_exception".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        manager.add_exception(exception).unwrap();
        assert_eq!(manager.exception_count(), 1);
        
        assert!(manager.remove_exception("test_exception"));
        assert_eq!(manager.exception_count(), 0);
    }

    #[test]
    fn test_get_all_context_exceptions() {
        let mut manager = GlobalExceptionManager::new();
        
        let exception1 = GlobalException {
            id: "all_context".to_string(),
            patterns: vec![r"\btest1\b".to_string()],
            description: "All context exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        let exception2 = GlobalException {
            id: "specific_context".to_string(),
            patterns: vec![r"\btest2\b".to_string()],
            description: "Specific context exception".to_string(),
            priority: 5,
            apply_to_all_contexts: false,
        };
        
        manager.add_exception(exception1).unwrap();
        manager.add_exception(exception2).unwrap();
        
        let all_context = manager.get_all_context_exceptions();
        assert_eq!(all_context.len(), 1);
        assert_eq!(all_context[0].id, "all_context");
    }

    #[test]
    fn test_matches_any() {
        let mut manager = GlobalExceptionManager::new();
        let exception = GlobalException {
            id: "test_exception".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        manager.add_exception(exception).unwrap();
        
        assert!(manager.matches_any("This is a test"));
        assert!(!manager.matches_any("This is not a match"));
    }
}
