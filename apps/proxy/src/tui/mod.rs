pub mod app;
pub mod config;
pub mod detection;
pub mod error;
pub mod help;
pub mod layout;
pub mod navigation;
pub mod performance;
pub mod realtime;
pub mod stats;
pub mod theme;
pub mod transformation;

#[cfg(test)]
mod config_test;
#[cfg(test)]
mod navigation_test;
#[cfg(test)]
mod realtime_test;
#[cfg(test)]
mod theme_test;

pub use app::TuiApp;
pub use config::TuiConfig;
pub use error::{TuiError, TuiResult};
