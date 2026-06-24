// Exception handling module
// Provides comprehensive exception handling for PII transformation

pub mod config;
pub mod engine;
pub mod global;
pub mod pii_type;
pub mod priority;
pub mod regex;
pub mod stats;
pub mod types;
pub mod validation;

pub use config::{ExceptionConfig, GlobalExceptionConfig, PIITypeExceptionConfig, RegexPatternConfig, ValidationConfig};
pub use engine::{ExceptionEngine, ExceptionEngineStats};
pub use global::GlobalExceptionManager;
pub use pii_type::PIITypeExceptionManager;
pub use priority::PriorityResolver;
pub use regex::RegexMatcher;
pub use stats::ExceptionStatsTracker;
pub use types::{
    ExceptionMatch, ExceptionResult, ExceptionStats, ExceptionType, GlobalException,
    PIITypeException, PriorityStrategy, RegexPattern, ValidationResult,
};
pub use validation::ExceptionValidator;
