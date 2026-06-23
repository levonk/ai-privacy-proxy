use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::debug;

/// Configuration change statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigStats {
    /// Total number of configuration loads
    pub total_loads: u64,
    /// Total number of configuration reloads
    pub total_reloads: u64,
    /// Total number of failed loads
    pub failed_loads: u64,
    /// Last successful load timestamp
    pub last_load_time: Option<DateTime<Utc>>,
    /// Last failed load timestamp
    pub last_failure_time: Option<DateTime<Utc>>,
    /// Last load source (file, env, etc.)
    pub last_load_source: Option<String>,
    /// Configuration version/hash
    pub config_version: String,
}

impl Default for ConfigStats {
    fn default() -> Self {
        ConfigStats {
            total_loads: 0,
            total_reloads: 0,
            failed_loads: 0,
            last_load_time: None,
            last_failure_time: None,
            last_load_source: None,
            config_version: "0".to_string(),
        }
    }
}

impl ConfigStats {
    /// Record a successful configuration load
    pub fn record_load(&mut self, source: &str) {
        self.total_loads += 1;
        self.last_load_time = Some(Utc::now());
        self.last_load_source = Some(source.to_string());
        self.config_version = Self::generate_version();
        debug!("Configuration loaded from: {}", source);
    }

    /// Record a configuration reload
    pub fn record_reload(&mut self, source: &str) {
        self.total_reloads += 1;
        self.total_loads += 1;
        self.last_load_time = Some(Utc::now());
        self.last_load_source = Some(source.to_string());
        self.config_version = Self::generate_version();
        debug!("Configuration reloaded from: {}", source);
    }

    /// Record a failed configuration load
    pub fn record_failure(&mut self, source: &str) {
        self.failed_loads += 1;
        self.last_failure_time = Some(Utc::now());
        debug!("Configuration load failed from: {}", source);
    }

    /// Generate a simple version hash
    fn generate_version() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("v{}", timestamp)
    }

    /// Get the success rate (0.0 to 1.0)
    pub fn success_rate(&self) -> f64 {
        if self.total_loads == 0 {
            return 1.0;
        }
        let successful = self.total_loads - self.failed_loads;
        successful as f64 / self.total_loads as f64
    }

    /// Get statistics summary
    pub fn summary(&self) -> String {
        format!(
            "ConfigStats: loads={}, reloads={}, failures={}, success_rate={:.2}%, version={}",
            self.total_loads,
            self.total_reloads,
            self.failed_loads,
            self.success_rate() * 100.0,
            self.config_version
        )
    }
}

/// Thread-safe configuration statistics tracker
pub struct ConfigStatsTracker {
    stats: Arc<RwLock<ConfigStats>>,
}

impl ConfigStatsTracker {
    /// Create a new statistics tracker
    pub fn new() -> Self {
        ConfigStatsTracker {
            stats: Arc::new(RwLock::new(ConfigStats::default())),
        }
    }

    /// Record a successful configuration load
    pub async fn record_load(&self, source: &str) {
        let mut stats = self.stats.write().await;
        stats.record_load(source);
    }

    /// Record a configuration reload
    pub async fn record_reload(&self, source: &str) {
        let mut stats = self.stats.write().await;
        stats.record_reload(source);
    }

    /// Record a failed configuration load
    pub async fn record_failure(&self, source: &str) {
        let mut stats = self.stats.write().await;
        stats.record_failure(source);
    }

    /// Get current statistics
    pub async fn get_stats(&self) -> ConfigStats {
        self.stats.read().await.clone()
    }

    /// Get statistics summary
    pub async fn summary(&self) -> String {
        let stats = self.stats.read().await;
        stats.summary()
    }

    /// Reset statistics
    pub async fn reset(&self) {
        let mut stats = self.stats.write().await;
        *stats = ConfigStats::default();
    }

    /// Get the current configuration version
    pub async fn get_version(&self) -> String {
        let stats = self.stats.read().await;
        stats.config_version.clone()
    }
}

impl Default for ConfigStatsTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Configuration change event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChangeEvent {
    /// Event timestamp
    pub timestamp: DateTime<Utc>,
    /// Event type (load, reload, failure)
    pub event_type: ConfigEventType,
    /// Configuration source
    pub source: String,
    /// Configuration version
    pub version: String,
    /// Optional error message for failures
    pub error: Option<String>,
}

/// Configuration event types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConfigEventType {
    Load,
    Reload,
    Failure,
}

/// Configuration change history
pub struct ConfigHistory {
    events: Arc<RwLock<Vec<ConfigChangeEvent>>>,
    max_events: usize,
}

impl ConfigHistory {
    /// Create a new configuration history tracker
    pub fn new(max_events: usize) -> Self {
        ConfigHistory {
            events: Arc::new(RwLock::new(Vec::new())),
            max_events,
        }
    }

    /// Record a configuration event
    pub async fn record_event(&self, event: ConfigChangeEvent) {
        let mut events = self.events.write().await;
        events.push(event);
        
        // Keep only the most recent events
        if events.len() > self.max_events {
            events.remove(0);
        }
    }

    /// Get all events
    pub async fn get_events(&self) -> Vec<ConfigChangeEvent> {
        self.events.read().await.clone()
    }

    /// Get recent events
    pub async fn get_recent_events(&self, count: usize) -> Vec<ConfigChangeEvent> {
        let events = self.events.read().await;
        let start = if events.len() > count {
            events.len() - count
        } else {
            0
        };
        events[start..].to_vec()
    }

    /// Clear all events
    pub async fn clear(&self) {
        let mut events = self.events.write().await;
        events.clear();
    }
}

impl Default for ConfigHistory {
    fn default() -> Self {
        Self::new(100) // Default to keeping last 100 events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_stats_record_load() {
        let mut stats = ConfigStats::default();
        stats.record_load("test.yaml");
        
        assert_eq!(stats.total_loads, 1);
        assert_eq!(stats.total_reloads, 0);
        assert!(stats.last_load_time.is_some());
        assert_eq!(stats.last_load_source, Some("test.yaml".to_string()));
    }

    #[test]
    fn test_config_stats_record_reload() {
        let mut stats = ConfigStats::default();
        stats.record_reload("test.yaml");
        
        assert_eq!(stats.total_loads, 1);
        assert_eq!(stats.total_reloads, 1);
    }

    #[test]
    fn test_config_stats_record_failure() {
        let mut stats = ConfigStats::default();
        stats.record_failure("test.yaml");
        
        assert_eq!(stats.failed_loads, 1);
        assert!(stats.last_failure_time.is_some());
    }

    #[test]
    fn test_config_stats_success_rate() {
        let mut stats = ConfigStats::default();
        stats.record_load("test1.yaml");
        stats.record_load("test2.yaml");
        stats.record_failure("test3.yaml");
        
        // 2 successful loads out of 2 total loads, 1 failure
        // success_rate = (total_loads - failed_loads) / total_loads = (2 - 1) / 2 = 0.5
        assert_eq!(stats.success_rate(), 0.5);
    }

    #[test]
    fn test_config_stats_summary() {
        let mut stats = ConfigStats::default();
        stats.record_load("test.yaml");
        
        let summary = stats.summary();
        assert!(summary.contains("loads=1"));
        assert!(summary.contains("success_rate"));
    }

    #[tokio::test]
    async fn test_stats_tracker() {
        let tracker = ConfigStatsTracker::new();
        tracker.record_load("test.yaml").await;
        
        let stats = tracker.get_stats().await;
        assert_eq!(stats.total_loads, 1);
    }

    #[tokio::test]
    async fn test_stats_tracker_reset() {
        let tracker = ConfigStatsTracker::new();
        tracker.record_load("test.yaml").await;
        tracker.reset().await;
        
        let stats = tracker.get_stats().await;
        assert_eq!(stats.total_loads, 0);
    }

    #[tokio::test]
    async fn test_config_history() {
        let history = ConfigHistory::new(10);
        let event = ConfigChangeEvent {
            timestamp: Utc::now(),
            event_type: ConfigEventType::Load,
            source: "test.yaml".to_string(),
            version: "v1".to_string(),
            error: None,
        };
        
        history.record_event(event).await;
        let events = history.get_events().await;
        assert_eq!(events.len(), 1);
    }

    #[tokio::test]
    async fn test_config_history_max_events() {
        let history = ConfigHistory::new(3);
        
        for i in 0..5 {
            let event = ConfigChangeEvent {
                timestamp: Utc::now(),
                event_type: ConfigEventType::Load,
                source: format!("test{}.yaml", i),
                version: format!("v{}", i),
                error: None,
            };
            history.record_event(event).await;
        }
        
        let events = history.get_events().await;
        assert_eq!(events.len(), 3); // Should keep only last 3
    }

    #[tokio::test]
    async fn test_config_history_recent() {
        let history = ConfigHistory::new(10);
        
        for i in 0..5 {
            let event = ConfigChangeEvent {
                timestamp: Utc::now(),
                event_type: ConfigEventType::Load,
                source: format!("test{}.yaml", i),
                version: format!("v{}", i),
                error: None,
            };
            history.record_event(event).await;
        }
        
        let recent = history.get_recent_events(2).await;
        assert_eq!(recent.len(), 2);
    }
}
