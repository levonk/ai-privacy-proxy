pub mod cache;
pub mod engine;
pub mod entity;
pub mod filtering;
pub mod language;
pub mod offsets;
pub mod optimize;
pub mod postprocessing;
pub mod preprocessing;
pub mod result;
pub mod stats;
pub mod types;

#[cfg(test)]
mod entity_test;
#[cfg(test)]
mod engine_test;
#[cfg(test)]
mod types_test;

pub use cache::{DetectionCache, CacheStats};
pub use engine::DetectionEngine;
pub use entity::PIIEntity;
pub use filtering::ConfidenceFilter;
pub use language::{Language, LanguageDetector};
pub use offsets::OffsetCalculator;
pub use postprocessing::Postprocessor;
pub use preprocessing::Preprocessor;
pub use result::{DetectionMetadata, DetectionResult, PIITypeStatistics};
pub use stats::{DetectionStats, TypeStats};
pub use types::PIIType;