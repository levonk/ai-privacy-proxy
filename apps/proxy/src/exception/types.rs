use regex::Regex;
use serde::{Deserialize, Serialize};

/// Exception types for excluding content from transformation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExceptionType {
    /// Regex pattern exception
    RegexPattern(RegexPattern),
    /// PII-type specific exception
    PIITypeException(PIITypeException),
    /// Global exception that applies to all PII types
    GlobalException(GlobalException),
}

/// Regex pattern exception configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegexPattern {
    /// Unique identifier for the pattern
    pub id: String,
    /// Regular expression pattern
    pub pattern: String,
    /// Description of what this pattern matches
    pub description: String,
    /// Priority level (higher = more important)
    pub priority: u32,
    /// Whether this pattern is case-sensitive
    pub case_sensitive: bool,
    /// Maximum number of matches allowed (None = unlimited)
    pub max_matches: Option<usize>,
}

impl RegexPattern {
    /// Create a new regex pattern
    pub fn new(
        id: String,
        pattern: String,
        description: String,
        priority: u32,
    ) -> Result<Self, regex::Error> {
        // Validate the pattern compiles
        let _ = Regex::new(&pattern)?;
        
        Ok(Self {
            id,
            pattern,
            description,
            priority,
            case_sensitive: false,
            max_matches: None,
        })
    }

    /// Compile the regex pattern
    pub fn compile(&self) -> Result<Regex, regex::Error> {
        let mut builder = RegexBuilder::new(&self.pattern);
        if !self.case_sensitive {
            builder.case_insensitive(true);
        }
        builder.build()
    }
}

/// PII-type specific exception
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PIITypeException {
    /// Unique identifier for the exception
    pub id: String,
    /// PII type this exception applies to
    pub pii_type: String,
    /// Patterns to exclude for this PII type
    pub patterns: Vec<String>,
    /// Description of the exception
    pub description: String,
    /// Priority level
    pub priority: u32,
}

/// Global exception that applies to all PII types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlobalException {
    /// Unique identifier for the exception
    pub id: String,
    /// Patterns to exclude globally
    pub patterns: Vec<String>,
    /// Description of the exception
    pub description: String,
    /// Priority level
    pub priority: u32,
    /// Whether this exception applies to all contexts
    pub apply_to_all_contexts: bool,
}

/// Exception match result
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionMatch {
    /// The exception that matched
    pub exception_id: String,
    /// The matched text
    pub matched_text: String,
    /// Start position in the original text
    pub start: usize,
    /// End position in the original text
    pub end: usize,
    /// Priority of the exception
    pub priority: u32,
}

/// Exception processing result
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExceptionResult {
    /// All matches found
    pub matches: Vec<ExceptionMatch>,
    /// Text with exceptions applied (excluded content preserved)
    pub processed_text: String,
    /// Statistics about exception processing
    pub stats: ExceptionStats,
}

/// Exception processing statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExceptionStats {
    /// Total number of exceptions evaluated
    pub total_exceptions: usize,
    /// Number of exceptions that matched
    pub matched_exceptions: usize,
    /// Total number of matches found
    pub total_matches: usize,
    /// Number of regex pattern matches
    pub regex_matches: usize,
    /// Number of PII-type exception matches
    pub pii_type_matches: usize,
    /// Number of global exception matches
    pub global_matches: usize,
    /// Processing time in milliseconds
    pub processing_time_ms: u64,
}

impl Default for ExceptionStats {
    fn default() -> Self {
        Self {
            total_exceptions: 0,
            matched_exceptions: 0,
            total_matches: 0,
            regex_matches: 0,
            pii_type_matches: 0,
            global_matches: 0,
            processing_time_ms: 0,
        }
    }
}

/// Exception priority resolution strategy
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PriorityStrategy {
    /// Highest priority wins
    HighestPriority,
    /// Lowest priority wins
    LowestPriority,
    /// First match wins
    FirstMatch,
    /// Last match wins
    LastMatch,
}

/// Exception validation result
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationResult {
    /// Whether the exception is valid
    pub is_valid: bool,
    /// Validation errors
    pub errors: Vec<String>,
    /// Validation warnings
    pub warnings: Vec<String>,
}

impl ValidationResult {
    /// Create a successful validation result
    pub fn success() -> Self {
        Self {
            is_valid: true,
            errors: vec![],
            warnings: vec![],
        }
    }

    /// Create a failed validation result
    pub fn failure(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            errors,
            warnings: vec![],
        }
    }

    /// Add a warning to the validation result
    pub fn with_warning(mut self, warning: String) -> Self {
        self.warnings.push(warning);
        self
    }

    /// Add multiple warnings to the validation result
    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        self.warnings.extend(warnings);
        self
    }
}

use regex::RegexBuilder;
