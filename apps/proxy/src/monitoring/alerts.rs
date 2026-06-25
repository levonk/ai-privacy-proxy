use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Alert severity level
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Alert condition type
#[derive(Debug, Clone)]
pub enum AlertCondition {
    /// Greater than threshold
    GreaterThan(f64),
    /// Less than threshold
    LessThan(f64),
    /// Equal to value
    EqualTo(f64),
    /// Not equal to value
    NotEqualTo(f64),
    /// Percentage change
    PercentageChange(f64),
}

/// Alert definition
#[derive(Debug, Clone)]
pub struct AlertDefinition {
    /// Alert name
    pub name: String,
    
    /// Metric to monitor
    pub metric: String,
    
    /// Alert condition
    pub condition: AlertCondition,
    
    /// Alert severity
    pub severity: AlertSeverity,
    
    /// Cooldown period between alerts
    pub cooldown: Duration,
    
    /// Whether the alert is enabled
    pub enabled: bool,
}

/// Alert event
#[derive(Debug, Clone)]
pub struct AlertEvent {
    /// Alert name
    pub name: String,
    
    /// Metric that triggered the alert
    pub metric: String,
    
    /// Current value
    pub current_value: f64,
    
    /// Threshold value
    pub threshold_value: f64,
    
    /// Alert severity
    pub severity: AlertSeverity,
    
    /// Timestamp
    pub timestamp: Instant,
    
    /// Message
    pub message: String,
}

/// Alert manager
pub struct AlertManager {
    alerts: Arc<Mutex<HashMap<String, AlertDefinition>>>,
    alert_events: Arc<Mutex<Vec<AlertEvent>>>,
    last_alert_times: Arc<Mutex<HashMap<String, Instant>>>,
    metric_values: Arc<Mutex<HashMap<String, f64>>>,
}

impl AlertManager {
    /// Create a new alert manager
    pub fn new() -> Self {
        Self {
            alerts: Arc::new(Mutex::new(HashMap::new())),
            alert_events: Arc::new(Mutex::new(Vec::new())),
            last_alert_times: Arc::new(Mutex::new(HashMap::new())),
            metric_values: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Add an alert definition
    pub fn add_alert(&self, alert: AlertDefinition) {
        let mut alerts = self.alerts.lock().unwrap();
        alerts.insert(alert.name.clone(), alert);
    }

    /// Remove an alert definition
    pub fn remove_alert(&self, name: &str) {
        let mut alerts = self.alerts.lock().unwrap();
        alerts.remove(name);
    }

    /// Enable/disable an alert
    pub fn set_alert_enabled(&self, name: &str, enabled: bool) {
        let mut alerts = self.alerts.lock().unwrap();
        if let Some(alert) = alerts.get_mut(name) {
            alert.enabled = enabled;
        }
    }

    /// Update a metric value and check alerts
    pub fn update_metric(&self, metric: &str, value: f64) {
        // Store the metric value
        let mut metric_values = self.metric_values.lock().unwrap();
        metric_values.insert(metric.to_string(), value);
        drop(metric_values);

        // Check alerts
        self.check_alerts(metric, value);
    }

    /// Check all alerts for a metric
    fn check_alerts(&self, metric: &str, value: f64) {
        let alerts = self.alerts.lock().unwrap();
        let mut last_alert_times = self.last_alert_times.lock().unwrap();
        let mut alert_events = self.alert_events.lock().unwrap();

        for (name, alert) in alerts.iter() {
            if !alert.enabled || alert.metric != metric {
                continue;
            }

            // Check cooldown
            if let Some(last_time) = last_alert_times.get(name) {
                if last_time.elapsed() < alert.cooldown {
                    continue;
                }
            }

            // Check condition
            let should_alert = match &alert.condition {
                AlertCondition::GreaterThan(threshold) => value > *threshold,
                AlertCondition::LessThan(threshold) => value < *threshold,
                AlertCondition::EqualTo(threshold) => (value - *threshold).abs() < 0.001,
                AlertCondition::NotEqualTo(threshold) => (value - *threshold).abs() >= 0.001,
                AlertCondition::PercentageChange(threshold) => {
                    let old_value = {
                        let metric_values = self.metric_values.lock().unwrap();
                        metric_values.get(metric).copied()
                    };
                    
                    if let Some(old) = old_value {
                        let change = ((value - old) / old.abs()).abs() * 100.0;
                        change > *threshold
                    } else {
                        false
                    }
                }
            };

            if should_alert {
                let threshold_value = match &alert.condition {
                    AlertCondition::GreaterThan(t) => *t,
                    AlertCondition::LessThan(t) => *t,
                    AlertCondition::EqualTo(t) => *t,
                    AlertCondition::NotEqualTo(t) => *t,
                    AlertCondition::PercentageChange(t) => *t,
                };

                let event = AlertEvent {
                    name: name.clone(),
                    metric: metric.to_string(),
                    current_value: value,
                    threshold_value,
                    severity: alert.severity.clone(),
                    timestamp: Instant::now(),
                    message: format!(
                        "Alert '{}': Metric '{}' is {} (threshold: {})",
                        name,
                        metric,
                        value,
                        threshold_value
                    ),
                };

                alert_events.push(event);
                last_alert_times.insert(name.clone(), Instant::now());
            }
        }
    }

    /// Get all alert events
    pub fn get_alert_events(&self) -> Vec<AlertEvent> {
        let alert_events = self.alert_events.lock().unwrap();
        alert_events.clone()
    }

    /// Get recent alert events within a duration
    pub fn get_recent_alerts(&self, duration: Duration) -> Vec<AlertEvent> {
        let alert_events = self.alert_events.lock().unwrap();
        alert_events
            .iter()
            .filter(|event| event.timestamp.elapsed() < duration)
            .cloned()
            .collect()
    }

    /// Get alert events by severity
    pub fn get_alerts_by_severity(&self, severity: AlertSeverity) -> Vec<AlertEvent> {
        let alert_events = self.alert_events.lock().unwrap();
        alert_events
            .iter()
            .filter(|event| event.severity == severity)
            .cloned()
            .collect()
    }

    /// Clear old alert events
    pub fn clear_old_alerts(&self, duration: Duration) {
        let mut alert_events = self.alert_events.lock().unwrap();
        alert_events.retain(|event| event.timestamp.elapsed() < duration);
    }

    /// Clear all alert events
    pub fn clear_all_alerts(&self) {
        let mut alert_events = self.alert_events.lock().unwrap();
        alert_events.clear();
    }

    /// Get alert statistics
    pub fn get_alert_stats(&self) -> AlertStats {
        let alert_events = self.alert_events.lock().unwrap();
        
        let total = alert_events.len();
        let critical = alert_events.iter().filter(|e| e.severity == AlertSeverity::Critical).count();
        let error = alert_events.iter().filter(|e| e.severity == AlertSeverity::Error).count();
        let warning = alert_events.iter().filter(|e| e.severity == AlertSeverity::Warning).count();
        let info = alert_events.iter().filter(|e| e.severity == AlertSeverity::Info).count();

        AlertStats {
            total,
            critical,
            error,
            warning,
            info,
        }
    }
}

impl Default for AlertManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Alert statistics
#[derive(Debug, Clone)]
pub struct AlertStats {
    pub total: usize,
    pub critical: usize,
    pub error: usize,
    pub warning: usize,
    pub info: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alert_manager() {
        let manager = AlertManager::new();
        
        let alert = AlertDefinition {
            name: "test_alert".to_string(),
            metric: "test_metric".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        
        manager.add_alert(alert);
        manager.update_metric("test_metric", 15.0);
        
        let events = manager.get_alert_events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].name, "test_alert");
    }

    #[test]
    fn test_alert_cooldown() {
        let manager = AlertManager::new();
        
        let alert = AlertDefinition {
            name: "test_alert".to_string(),
            metric: "test_metric".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_millis(100),
            enabled: true,
        };
        
        manager.add_alert(alert);
        manager.update_metric("test_metric", 15.0);
        manager.update_metric("test_metric", 20.0); // Should be ignored due to cooldown
        
        let events = manager.get_alert_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_alert_conditions() {
        let manager = AlertManager::new();
        
        // Greater than
        let alert1 = AlertDefinition {
            name: "greater_alert".to_string(),
            metric: "metric1".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        manager.add_alert(alert1);
        
        // Less than
        let alert2 = AlertDefinition {
            name: "less_alert".to_string(),
            metric: "metric2".to_string(),
            condition: AlertCondition::LessThan(5.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        manager.add_alert(alert2);
        
        manager.update_metric("metric1", 15.0);
        manager.update_metric("metric2", 3.0);
        
        let events = manager.get_alert_events();
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn test_alert_disabled() {
        let manager = AlertManager::new();
        
        let alert = AlertDefinition {
            name: "test_alert".to_string(),
            metric: "test_metric".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: false,
        };
        
        manager.add_alert(alert);
        manager.update_metric("test_metric", 15.0);
        
        let events = manager.get_alert_events();
        assert_eq!(events.len(), 0);
    }

    #[test]
    fn test_alert_stats() {
        let manager = AlertManager::new();
        
        let alert1 = AlertDefinition {
            name: "critical_alert".to_string(),
            metric: "metric1".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Critical,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        manager.add_alert(alert1);
        
        let alert2 = AlertDefinition {
            name: "warning_alert".to_string(),
            metric: "metric2".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        manager.add_alert(alert2);
        
        manager.update_metric("metric1", 15.0);
        manager.update_metric("metric2", 15.0);
        
        let stats = manager.get_alert_stats();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.critical, 1);
        assert_eq!(stats.warning, 1);
    }

    #[test]
    fn test_clear_old_alerts() {
        let manager = AlertManager::new();
        
        let alert = AlertDefinition {
            name: "test_alert".to_string(),
            metric: "test_metric".to_string(),
            condition: AlertCondition::GreaterThan(10.0),
            severity: AlertSeverity::Warning,
            cooldown: Duration::from_secs(1),
            enabled: true,
        };
        
        manager.add_alert(alert);
        manager.update_metric("test_metric", 15.0);
        
        std::thread::sleep(Duration::from_millis(10));
        manager.clear_old_alerts(Duration::from_millis(5));
        
        let events = manager.get_alert_events();
        assert_eq!(events.len(), 0);
    }
}
