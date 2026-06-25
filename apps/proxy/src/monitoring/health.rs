use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

/// Detailed health check status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedHealthStatus {
    /// Overall health status
    pub status: HealthState,
    
    /// Service uptime
    pub uptime_seconds: u64,
    
    /// Version information
    pub version: String,
    
    /// Component health statuses
    pub components: HashMap<String, ComponentHealth>,
    
    /// Last health check time
    pub last_check: String,
}

/// Health state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthState {
    Healthy,
    Degraded,
    Unhealthy,
}

/// Component health status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    /// Component name
    pub name: String,
    
    /// Component status
    pub status: HealthState,
    
    /// Response time in milliseconds
    pub response_time_ms: Option<u64>,
    
    /// Additional details
    pub details: HashMap<String, String>,
    
    /// Last check time
    pub last_check: String,
}

/// Health check manager
pub struct HealthCheckManager {
    start_time: Instant,
    components: HashMap<String, ComponentHealth>,
}

impl HealthCheckManager {
    /// Create a new health check manager
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            components: HashMap::new(),
        }
    }

    /// Register a component for health checking
    pub fn register_component(&mut self, name: &str) {
        let component = ComponentHealth {
            name: name.to_string(),
            status: HealthState::Healthy,
            response_time_ms: None,
            details: HashMap::new(),
            last_check: chrono::Utc::now().to_rfc3339(),
        };
        self.components.insert(name.to_string(), component);
    }

    /// Update component health status
    pub fn update_component_health(
        &mut self,
        name: &str,
        status: HealthState,
        response_time_ms: Option<u64>,
        details: HashMap<String, String>,
    ) {
        if let Some(component) = self.components.get_mut(name) {
            component.status = status;
            component.response_time_ms = response_time_ms;
            component.details = details;
            component.last_check = chrono::Utc::now().to_rfc3339();
        }
    }

    /// Check component health with a function
    pub fn check_component<F>(&mut self, name: &str, check_fn: F) -> ComponentHealth
    where
        F: FnOnce() -> Result<(HealthState, HashMap<String, String>), Box<dyn std::error::Error>>,
    {
        let start = Instant::now();
        let result = check_fn();
        let response_time = start.elapsed().as_millis() as u64;

        let (status, details) = match result {
            Ok((status, details)) => (status, details),
            Err(e) => (
                HealthState::Unhealthy,
                {
                    let mut error_details = HashMap::new();
                    error_details.insert("error".to_string(), e.to_string());
                    error_details
                }
            ),
        };

        let component = ComponentHealth {
            name: name.to_string(),
            status: status.clone(),
            response_time_ms: Some(response_time),
            details,
            last_check: chrono::Utc::now().to_rfc3339(),
        };

        self.components.insert(name.to_string(), component.clone());
        component
    }

    /// Get overall health status
    pub fn get_health_status(&self) -> DetailedHealthStatus {
        let overall_status = if self.components.is_empty() {
            HealthState::Healthy
        } else {
            let has_unhealthy = self.components.values().any(|c| c.status == HealthState::Unhealthy);
            let has_degraded = self.components.values().any(|c| c.status == HealthState::Degraded);
            
            if has_unhealthy {
                HealthState::Unhealthy
            } else if has_degraded {
                HealthState::Degraded
            } else {
                HealthState::Healthy
            }
        };

        DetailedHealthStatus {
            status: overall_status,
            uptime_seconds: self.start_time.elapsed().as_secs(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            components: self.components.clone(),
            last_check: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Get component health
    pub fn get_component_health(&self, name: &str) -> Option<&ComponentHealth> {
        self.components.get(name)
    }

    /// Check if system is healthy
    pub fn is_healthy(&self) -> bool {
        let status = self.get_health_status();
        status.status == HealthState::Healthy
    }

    /// Check if system is degraded or unhealthy
    pub fn is_degraded(&self) -> bool {
        let status = self.get_health_status();
        status.status != HealthState::Healthy
    }
}

impl Default for HealthCheckManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Health check trait for components
pub trait HealthCheck {
    /// Check health of the component
    fn check_health(&self) -> Result<(HealthState, HashMap<String, String>), Box<dyn std::error::Error>>;
    
    /// Get component name
    fn name(&self) -> &str;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check_manager() {
        let mut manager = HealthCheckManager::new();
        manager.register_component("test_component");
        
        let mut details = HashMap::new();
        details.insert("test".to_string(), "value".to_string());
        manager.update_component_health("test_component", HealthState::Healthy, Some(10), details);
        
        let health = manager.get_health_status();
        assert_eq!(health.status, HealthState::Healthy);
        assert!(health.components.contains_key("test_component"));
    }

    #[test]
    fn test_overall_health_status() {
        let mut manager = HealthCheckManager::new();
        manager.register_component("component1");
        manager.register_component("component2");
        
        let details = HashMap::new();
        manager.update_component_health("component1", HealthState::Healthy, Some(10), details.clone());
        manager.update_component_health("component2", HealthState::Degraded, Some(20), details);
        
        let health = manager.get_health_status();
        assert_eq!(health.status, HealthState::Degraded);
    }

    #[test]
    fn test_unhealthy_overall_status() {
        let mut manager = HealthCheckManager::new();
        manager.register_component("component1");
        manager.register_component("component2");
        
        let details = HashMap::new();
        manager.update_component_health("component1", HealthState::Healthy, Some(10), details.clone());
        manager.update_component_health("component2", HealthState::Unhealthy, Some(20), details);
        
        let health = manager.get_health_status();
        assert_eq!(health.status, HealthState::Unhealthy);
    }

    #[test]
    fn test_check_component() {
        let mut manager = HealthCheckManager::new();
        
        let component = manager.check_component("test_component", || {
            Ok((HealthState::Healthy, {
                let mut details = HashMap::new();
                details.insert("test".to_string(), "value".to_string());
                details
            }))
        });
        
        assert_eq!(component.status, HealthState::Healthy);
        assert!(component.response_time_ms.is_some());
    }

    #[test]
    fn test_check_component_error() {
        let mut manager = HealthCheckManager::new();
        
        let component = manager.check_component("test_component", || {
            Err::<_, Box<dyn std::error::Error>>("Test error".into())
        });
        
        assert_eq!(component.status, HealthState::Unhealthy);
        assert!(component.details.contains_key("error"));
    }

    #[test]
    fn test_is_healthy() {
        let mut manager = HealthCheckManager::new();
        manager.register_component("test_component");
        
        let details = HashMap::new();
        manager.update_component_health("test_component", HealthState::Healthy, Some(10), details);
        
        assert!(manager.is_healthy());
    }

    #[test]
    fn test_is_degraded() {
        let mut manager = HealthCheckManager::new();
        manager.register_component("test_component");
        
        let details = HashMap::new();
        manager.update_component_health("test_component", HealthState::Degraded, Some(10), details);
        
        assert!(manager.is_degraded());
    }
}
