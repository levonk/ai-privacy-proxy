use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Health check status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    /// Overall health status
    pub status: String,
    
    /// Model availability status
    pub model_available: bool,
    
    /// Service uptime in seconds
    pub uptime_seconds: u64,
    
    /// Version information
    pub version: String,
}

impl HealthStatus {
    /// Create a new health status
    pub fn new(model_available: bool, start_time: Instant) -> Self {
        Self {
            status: if model_available { "healthy".to_string() } else { "degraded".to_string() },
            model_available,
            uptime_seconds: start_time.elapsed().as_secs(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// Create a degraded health status
    pub fn degraded(start_time: Instant) -> Self {
        Self {
            status: "degraded".to_string(),
            model_available: false,
            uptime_seconds: start_time.elapsed().as_secs(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// Create a healthy health status
    pub fn healthy(start_time: Instant) -> Self {
        Self {
            status: "healthy".to_string(),
            model_available: true,
            uptime_seconds: start_time.elapsed().as_secs(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_creation() {
        let start = Instant::now();
        let status = HealthStatus::healthy(start);
        assert_eq!(status.status, "healthy");
        assert!(status.model_available);
    }

    #[test]
    fn test_degraded_status() {
        let start = Instant::now();
        let status = HealthStatus::degraded(start);
        assert_eq!(status.status, "degraded");
        assert!(!status.model_available);
    }
}
