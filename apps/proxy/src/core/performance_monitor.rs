use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// Performance metric
#[derive(Debug, Clone)]
pub struct PerformanceMetric {
    /// Metric name
    pub name: String,
    
    /// Total duration
    pub duration: Duration,
    
    /// Timestamp
    pub timestamp: Instant,
    
    /// Additional metadata
    pub metadata: Option<String>,
}

/// Performance statistics
#[derive(Debug, Clone, Default)]
pub struct PerformanceStats {
    /// Total operations
    pub total_operations: u64,
    
    /// Total duration
    pub total_duration: Duration,
    
    /// Minimum duration
    pub min_duration: Duration,
    
    /// Maximum duration
    pub max_duration: Duration,
    
    /// Average duration
    pub avg_duration: Duration,
}

impl PerformanceStats {
    /// Calculate average duration
    pub fn calculate_average(&mut self) {
        if self.total_operations > 0 {
            let total_ms = self.total_duration.as_millis() as f64;
            self.avg_duration = Duration::from_millis((total_ms / self.total_operations as f64) as u64);
        }
    }

    /// Get operations per second
    pub fn ops_per_second(&self) -> f64 {
        let total_secs = self.total_duration.as_secs_f64();
        if total_secs > 0.0 {
            self.total_operations as f64 / total_secs
        } else {
            0.0
        }
    }
}

/// Performance monitor for tracking metrics
pub struct PerformanceMonitor {
    /// Metrics storage
    metrics: Arc<tokio::sync::RwLock<Vec<PerformanceMetric>>>,
    
    /// Statistics by operation name
    stats: Arc<tokio::sync::RwLock<std::collections::HashMap<String, PerformanceStats>>>,
    
    /// Maximum number of metrics to keep
    max_metrics: usize,
}

impl PerformanceMonitor {
    /// Create a new performance monitor
    pub fn new(max_metrics: usize) -> Self {
        info!("Creating performance monitor with max_metrics={}", max_metrics);
        Self {
            metrics: Arc::new(tokio::sync::RwLock::new(Vec::new())),
            stats: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
            max_metrics,
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(1000)
    }

    /// Record a performance metric
    pub async fn record_metric(&self, name: String, duration: Duration, metadata: Option<String>) {
        let metric = PerformanceMetric {
            name: name.clone(),
            duration,
            timestamp: Instant::now(),
            metadata,
        };

        // Store metric
        let mut metrics = self.metrics.write().await;
        metrics.push(metric);
        
        // Trim if over limit
        if metrics.len() > self.max_metrics {
            metrics.remove(0);
        }

        // Update statistics
        let mut stats = self.stats.write().await;
        let stat = stats.entry(name.clone()).or_insert_with(PerformanceStats::default);
        stat.total_operations += 1;
        stat.total_duration += duration;
        
        if stat.min_duration.is_zero() || duration < stat.min_duration {
            stat.min_duration = duration;
        }
        
        if duration > stat.max_duration {
            stat.max_duration = duration;
        }
        
        stat.calculate_average();

        debug!("Recorded metric: {} ({:?})", name, duration);
    }

    /// Get statistics for a specific operation
    pub async fn get_stats(&self, name: &str) -> Option<PerformanceStats> {
        let stats = self.stats.read().await;
        stats.get(name).cloned()
    }

    /// Get all statistics
    pub async fn get_all_stats(&self) -> std::collections::HashMap<String, PerformanceStats> {
        let stats = self.stats.read().await;
        stats.clone()
    }

    /// Get recent metrics for a specific operation
    pub async fn get_recent_metrics(&self, name: &str, limit: usize) -> Vec<PerformanceMetric> {
        let metrics = self.metrics.read().await;
        metrics
            .iter()
            .rev()
            .filter(|m| m.name == name)
            .take(limit)
            .cloned()
            .collect()
    }

    /// Get all recent metrics
    pub async fn get_all_recent_metrics(&self, limit: usize) -> Vec<PerformanceMetric> {
        let metrics = self.metrics.read().await;
        metrics
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    /// Clear all metrics
    pub async fn clear(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.clear();
        
        let mut stats = self.stats.write().await;
        stats.clear();
        
        info!("Performance monitor cleared");
    }

    /// Get the number of stored metrics
    pub async fn metric_count(&self) -> usize {
        let metrics = self.metrics.read().await;
        metrics.len()
    }

    /// Check if performance targets are met
    pub async fn check_targets(&self, targets: &std::collections::HashMap<String, Duration>) -> Vec<String> {
        let stats = self.stats.read().await;
        let mut violations = Vec::new();

        for (name, target) in targets {
            if let Some(stat) = stats.get(name) {
                if stat.avg_duration > *target {
                    violations.push(format!(
                        "{}: avg duration {:?} exceeds target {:?}",
                        name, stat.avg_duration, target
                    ));
                }
            }
        }

        violations
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::with_default_config()
    }
}

/// Helper for timing operations
pub struct PerformanceTimer {
    name: String,
    monitor: Arc<PerformanceMonitor>,
    start: Instant,
    metadata: Option<String>,
}

impl PerformanceTimer {
    /// Create a new performance timer
    pub fn new(name: String, monitor: Arc<PerformanceMonitor>) -> Self {
        Self {
            name,
            monitor,
            start: Instant::now(),
            metadata: None,
        }
    }

    /// Set metadata for this timer
    pub fn with_metadata(mut self, metadata: String) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Stop the timer and record the metric
    pub async fn stop(self) {
        let duration = self.start.elapsed();
        self.monitor
            .record_metric(self.name, duration, self.metadata)
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_performance_monitor_creation() {
        let monitor = PerformanceMonitor::with_default_config();
        assert_eq!(monitor.metric_count().await, 0);
    }

    #[tokio::test]
    async fn test_record_metric() {
        let monitor = PerformanceMonitor::with_default_config();
        monitor
            .record_metric("test_op".to_string(), Duration::from_millis(100), None)
            .await;
        
        assert_eq!(monitor.metric_count().await, 1);
    }

    #[tokio::test]
    async fn test_get_stats() {
        let monitor = PerformanceMonitor::with_default_config();
        monitor
            .record_metric("test_op".to_string(), Duration::from_millis(100), None)
            .await;
        
        let stats = monitor.get_stats("test_op").await;
        assert!(stats.is_some());
        assert_eq!(stats.unwrap().total_operations, 1);
    }

    #[tokio::test]
    async fn test_performance_timer() {
        let monitor = Arc::new(PerformanceMonitor::with_default_config());
        
        let timer = PerformanceTimer::new("timer_test".to_string(), monitor.clone());
        std::thread::sleep(Duration::from_millis(50));
        timer.stop().await;
        
        let stats = monitor.get_stats("timer_test").await;
        assert!(stats.is_some());
    }

    #[tokio::test]
    async fn test_check_targets() {
        let monitor = PerformanceMonitor::with_default_config();
        monitor
            .record_metric("fast_op".to_string(), Duration::from_millis(10), None)
            .await;
        monitor
            .record_metric("slow_op".to_string(), Duration::from_millis(200), None)
            .await;
        
        let mut targets = std::collections::HashMap::new();
        targets.insert("fast_op".to_string(), Duration::from_millis(50));
        targets.insert("slow_op".to_string(), Duration::from_millis(100));
        
        let violations = monitor.check_targets(&targets).await;
        assert_eq!(violations.len(), 1); // Only slow_op violates
    }

    #[tokio::test]
    async fn test_clear() {
        let monitor = PerformanceMonitor::with_default_config();
        monitor
            .record_metric("test".to_string(), Duration::from_millis(100), None)
            .await;
        
        monitor.clear().await;
        assert_eq!(monitor.metric_count().await, 0);
    }
}
