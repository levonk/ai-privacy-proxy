use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Prometheus-compatible metrics collection
#[derive(Debug, Clone)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub labels: HashMap<String, String>,
    pub metric_type: MetricType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Summary,
}

/// Metrics collector for the Privacy Orchestrator
pub struct MetricsCollector {
    counters: Arc<Mutex<HashMap<String, f64>>>,
    gauges: Arc<Mutex<HashMap<String, f64>>>,
    histograms: Arc<Mutex<HashMap<String, Vec<f64>>>>,
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new() -> Self {
        Self {
            counters: Arc::new(Mutex::new(HashMap::new())),
            gauges: Arc::new(Mutex::new(HashMap::new())),
            histograms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Increment a counter metric
    pub fn increment_counter(&self, name: &str, value: f64) {
        let mut counters = self.counters.lock().unwrap();
        *counters.entry(name.to_string()).or_insert(0.0) += value;
    }

    /// Set a gauge metric
    pub fn set_gauge(&self, name: &str, value: f64) {
        let mut gauges = self.gauges.lock().unwrap();
        gauges.insert(name.to_string(), value);
    }

    /// Record a histogram observation
    pub fn observe_histogram(&self, name: &str, value: f64) {
        let mut histograms = self.histograms.lock().unwrap();
        histograms.entry(name.to_string()).or_insert_with(Vec::new).push(value);
    }

    /// Get all metrics in Prometheus format
    pub fn get_prometheus_metrics(&self) -> String {
        let mut output = String::new();

        // Counters
        let counters = self.counters.lock().unwrap();
        for (name, value) in counters.iter() {
            output.push_str(&format!("# TYPE {} counter\n", name));
            output.push_str(&format!("{} {}\n", name, value));
        }

        // Gauges
        let gauges = self.gauges.lock().unwrap();
        for (name, value) in gauges.iter() {
            output.push_str(&format!("# TYPE {} gauge\n", name));
            output.push_str(&format!("{} {}\n", name, value));
        }

        // Histograms (simplified - just count and sum)
        let histograms = self.histograms.lock().unwrap();
        for (name, values) in histograms.iter() {
            output.push_str(&format!("# TYPE {} histogram\n", name));
            output.push_str(&format!("{}_count {}\n", name, values.len()));
            output.push_str(&format!("{}_sum {}\n", name, values.iter().sum::<f64>()));
        }

        output
    }

    /// Get counter value
    pub fn get_counter(&self, name: &str) -> Option<f64> {
        let counters = self.counters.lock().unwrap();
        counters.get(name).copied()
    }

    /// Get gauge value
    pub fn get_gauge(&self, name: &str) -> Option<f64> {
        let gauges = self.gauges.lock().unwrap();
        gauges.get(name).copied()
    }

    /// Reset all metrics
    pub fn reset(&self) {
        let mut counters = self.counters.lock().unwrap();
        counters.clear();
        
        let mut gauges = self.gauges.lock().unwrap();
        gauges.clear();
        
        let mut histograms = self.histograms.lock().unwrap();
        histograms.clear();
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Performance timer for measuring operation duration
pub struct PerformanceTimer {
    start: Instant,
    operation: String,
    metrics: Arc<MetricsCollector>,
}

impl PerformanceTimer {
    /// Start a new performance timer
    pub fn start(operation: &str, metrics: Arc<MetricsCollector>) -> Self {
        Self {
            start: Instant::now(),
            operation: operation.to_string(),
            metrics,
        }
    }

    /// Stop the timer and record the duration
    pub fn stop(self) {
        let duration = self.start.elapsed().as_millis() as f64;
        self.metrics.observe_histogram(&format!("{}_duration_ms", self.operation), duration);
    }
}

impl Drop for PerformanceTimer {
    fn drop(&mut self) {
        let duration = self.start.elapsed().as_millis() as f64;
        self.metrics.observe_histogram(&format!("{}_duration_ms", self.operation), duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector() {
        let collector = MetricsCollector::new();
        
        collector.increment_counter("requests_total", 1.0);
        collector.increment_counter("requests_total", 2.0);
        
        assert_eq!(collector.get_counter("requests_total"), Some(3.0));
    }

    #[test]
    fn test_gauge() {
        let collector = MetricsCollector::new();
        
        collector.set_gauge("active_connections", 10.0);
        collector.set_gauge("active_connections", 15.0);
        
        assert_eq!(collector.get_gauge("active_connections"), Some(15.0));
    }

    #[test]
    fn test_histogram() {
        let collector = MetricsCollector::new();
        
        collector.observe_histogram("request_duration_ms", 10.0);
        collector.observe_histogram("request_duration_ms", 20.0);
        collector.observe_histogram("request_duration_ms", 30.0);
        
        let metrics = collector.get_prometheus_metrics();
        assert!(metrics.contains("request_duration_ms_count 3"));
        assert!(metrics.contains("request_duration_ms_sum 60"));
    }

    #[test]
    fn test_prometheus_format() {
        let collector = MetricsCollector::new();
        
        collector.increment_counter("requests_total", 5.0);
        collector.set_gauge("active_connections", 10.0);
        
        let metrics = collector.get_prometheus_metrics();
        assert!(metrics.contains("# TYPE requests_total counter"));
        assert!(metrics.contains("requests_total 5"));
        assert!(metrics.contains("# TYPE active_connections gauge"));
        assert!(metrics.contains("active_connections 10"));
    }

    #[test]
    fn test_reset() {
        let collector = MetricsCollector::new();
        
        collector.increment_counter("requests_total", 5.0);
        collector.set_gauge("active_connections", 10.0);
        
        collector.reset();
        
        assert_eq!(collector.get_counter("requests_total"), None);
        assert_eq!(collector.get_gauge("active_connections"), None);
    }

    #[test]
    fn test_performance_timer() {
        let collector = Arc::new(MetricsCollector::new());
        
        {
            let _timer = PerformanceTimer::start("test_operation", collector.clone());
            std::thread::sleep(Duration::from_millis(10));
        }
        
        let metrics = collector.get_prometheus_metrics();
        assert!(metrics.contains("test_operation_duration_ms"));
    }
}
