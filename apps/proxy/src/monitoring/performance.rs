use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Performance metrics for operations
pub struct PerformanceMetrics {
    operations: Arc<Mutex<HashMap<String, OperationStats>>>,
}

/// Statistics for a specific operation
#[derive(Debug, Clone)]
pub struct OperationStats {
    /// Operation name
    pub name: String,
    
    /// Total number of operations
    pub count: usize,
    
    /// Total duration in milliseconds
    pub total_duration_ms: u64,
    
    /// Minimum duration in milliseconds
    pub min_duration_ms: u64,
    
    /// Maximum duration in milliseconds
    pub max_duration_ms: u64,
    
    /// Number of successful operations
    pub success_count: usize,
    
    /// Number of failed operations
    pub failure_count: usize,
}

impl OperationStats {
    /// Calculate average duration
    pub fn average_duration_ms(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.total_duration_ms as f64 / self.count as f64
        }
    }

    /// Calculate success rate
    pub fn success_rate(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.success_count as f64 / self.count as f64
        }
    }
}

impl PerformanceMetrics {
    /// Create new performance metrics
    pub fn new() -> Self {
        Self {
            operations: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Record an operation
    pub fn record_operation(&self, name: &str, duration_ms: u64, success: bool) {
        let mut operations = self.operations.lock().unwrap();
        
        let stats = operations.entry(name.to_string()).or_insert_with(|| OperationStats {
            name: name.to_string(),
            count: 0,
            total_duration_ms: 0,
            min_duration_ms: u64::MAX,
            max_duration_ms: 0,
            success_count: 0,
            failure_count: 0,
        });

        stats.count += 1;
        stats.total_duration_ms += duration_ms;
        stats.min_duration_ms = stats.min_duration_ms.min(duration_ms);
        stats.max_duration_ms = stats.max_duration_ms.max(duration_ms);

        if success {
            stats.success_count += 1;
        } else {
            stats.failure_count += 1;
        }
    }

    /// Get statistics for an operation
    pub fn get_operation_stats(&self, name: &str) -> Option<OperationStats> {
        let operations = self.operations.lock().unwrap();
        operations.get(name).cloned()
    }

    /// Get all operation statistics
    pub fn get_all_stats(&self) -> HashMap<String, OperationStats> {
        let operations = self.operations.lock().unwrap();
        operations.clone()
    }

    /// Get operations sorted by average duration
    pub fn get_slowest_operations(&self, limit: usize) -> Vec<OperationStats> {
        let operations = self.operations.lock().unwrap();
        let mut stats: Vec<_> = operations.values().cloned().collect();
        stats.sort_by(|a, b| {
            b.average_duration_ms()
                .partial_cmp(&a.average_duration_ms())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        stats.truncate(limit);
        stats
    }

    /// Get operations with lowest success rate
    pub fn get_least_reliable_operations(&self, limit: usize) -> Vec<OperationStats> {
        let operations = self.operations.lock().unwrap();
        let mut stats: Vec<_> = operations.values().cloned().collect();
        stats.sort_by(|a, b| {
            a.success_rate()
                .partial_cmp(&b.success_rate())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        stats.truncate(limit);
        stats
    }

    /// Reset all metrics
    pub fn reset(&self) {
        let mut operations = self.operations.lock().unwrap();
        operations.clear();
    }
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Performance timer for measuring operation duration
pub struct PerfTimer {
    start: Instant,
    operation: String,
    metrics: Arc<PerformanceMetrics>,
    stopped: bool,
}

impl PerfTimer {
    /// Start a new performance timer
    pub fn start(operation: &str, metrics: Arc<PerformanceMetrics>) -> Self {
        Self {
            start: Instant::now(),
            operation: operation.to_string(),
            metrics,
            stopped: false,
        }
    }

    /// Stop the timer and record the operation as successful
    pub fn stop_success(mut self) {
        let duration = self.start.elapsed().as_millis() as u64;
        self.metrics.record_operation(&self.operation, duration, true);
        self.stopped = true;
    }

    /// Stop the timer and record the operation as failed
    pub fn stop_failure(mut self) {
        let duration = self.start.elapsed().as_millis() as u64;
        self.metrics.record_operation(&self.operation, duration, false);
        self.stopped = true;
    }
}

impl Drop for PerfTimer {
    fn drop(&mut self) {
        if !self.stopped {
            let duration = self.start.elapsed().as_millis() as u64;
            self.metrics.record_operation(&self.operation, duration, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_performance_metrics() {
        let metrics = PerformanceMetrics::new();
        
        metrics.record_operation("test_operation", 100, true);
        metrics.record_operation("test_operation", 200, true);
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.count, 2);
        assert_eq!(stats.average_duration_ms(), 150.0);
    }

    #[test]
    fn test_success_rate() {
        let metrics = PerformanceMetrics::new();
        
        metrics.record_operation("test_operation", 100, true);
        metrics.record_operation("test_operation", 200, false);
        metrics.record_operation("test_operation", 150, true);
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.success_rate(), 0.6666666666666666);
    }

    #[test]
    fn test_min_max_duration() {
        let metrics = PerformanceMetrics::new();
        
        metrics.record_operation("test_operation", 100, true);
        metrics.record_operation("test_operation", 200, true);
        metrics.record_operation("test_operation", 150, true);
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.min_duration_ms, 100);
        assert_eq!(stats.max_duration_ms, 200);
    }

    #[test]
    fn test_slowest_operations() {
        let metrics = PerformanceMetrics::new();
        
        metrics.record_operation("fast", 10, true);
        metrics.record_operation("slow", 1000, true);
        metrics.record_operation("medium", 100, true);
        
        let slowest = metrics.get_slowest_operations(2);
        assert_eq!(slowest.len(), 2);
        assert_eq!(slowest[0].name, "slow");
    }

    #[test]
    fn test_least_reliable() {
        let metrics = PerformanceMetrics::new();
        
        metrics.record_operation("reliable", 100, true);
        metrics.record_operation("reliable", 100, true);
        metrics.record_operation("unreliable", 100, false);
        metrics.record_operation("unreliable", 100, false);
        
        let least_reliable = metrics.get_least_reliable_operations(2);
        assert_eq!(least_reliable[0].name, "unreliable");
    }

    #[test]
    fn test_perf_timer() {
        let metrics = Arc::new(PerformanceMetrics::new());
        
        {
            let _timer = PerfTimer::start("test_operation", metrics.clone());
            std::thread::sleep(Duration::from_millis(10));
        }
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.count, 1);
        assert!(stats.total_duration_ms >= 10);
    }

    #[test]
    fn test_perf_timer_success() {
        let metrics = Arc::new(PerformanceMetrics::new());
        
        let timer = PerfTimer::start("test_operation", metrics.clone());
        std::thread::sleep(Duration::from_millis(10));
        timer.stop_success();
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.success_count, 1);
    }

    #[test]
    fn test_perf_timer_failure() {
        let metrics = Arc::new(PerformanceMetrics::new());
        
        let timer = PerfTimer::start("test_operation", metrics.clone());
        std::thread::sleep(Duration::from_millis(10));
        timer.stop_failure();
        
        let stats = metrics.get_operation_stats("test_operation").unwrap();
        assert_eq!(stats.failure_count, 1);
    }
}
