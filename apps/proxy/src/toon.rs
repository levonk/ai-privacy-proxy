pub mod config;
pub mod formatter;
pub mod serialize;
pub mod types;
pub mod validation;

#[cfg(test)]
mod integration_test;

pub use config::ToonConfig;
pub use formatter::ToonFormatter;
pub use serialize::{serialize_to_toon, serialize_to_toon_with_key_folding, serialize_to_toon_with_options};
pub use types::{ToonDetectionOutput, ToonDetectionResult};
pub use validation::validate_toon_output;