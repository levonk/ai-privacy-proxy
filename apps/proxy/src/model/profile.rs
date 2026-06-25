use anyhow::Result;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// Performance profiling metrics for model operations
#[derive(Debug, Clone)]
pub struct ProfileMetrics {
    /// Total time for the operation
    pub total_duration: Duration,
    
    /// Time spent loading configuration
    pub config_load_duration: Duration,
    
    /// Time spent loading model weights
    pub weights_load_duration: Duration,
    
    /// Time spent initializing the model
    pub init_duration: Duration,
    
    /// Memory usage in bytes
    pub memory_usage_bytes: Option<u64>,
}

impl ProfileMetrics {
    /// Create empty metrics
    pub fn new() -> Self {
        Self {
            total_duration: Duration::ZERO,
            config_load_duration: Duration::ZERO,
            weights_load_duration: Duration::ZERO,
            init_duration: Duration::ZERO,
            memory_usage_bytes: None,
        }
    }
    
    /// Calculate the percentage of total time spent on each phase
    pub fn phase_percentages(&self) -> (f64, f64, f64) {
        let total_ms = self.total_duration.as_millis() as f64;
        if total_ms == 0.0 {
            return (0.0, 0.0, 0.0);
        }
        
        let config_pct = (self.config_load_duration.as_millis() as f64 / total_ms) * 100.0;
        let weights_pct = (self.weights_load_duration.as_millis() as f64 / total_ms) * 100.0;
        let init_pct = (self.init_duration.as_millis() as f64 / total_ms) * 100.0;
        
        (config_pct, weights_pct, init_pct)
    }
    
    /// Check if any phase exceeds the target threshold
    pub fn identify_bottlenecks(&self, target_ms: u64) -> Vec<String> {
        let mut bottlenecks = Vec::new();
        
        if self.config_load_duration.as_millis() > target_ms as u128 {
            bottlenecks.push(format!(
                "Config loading exceeded target: {}ms (target: {}ms)",
                self.config_load_duration.as_millis(),
                target_ms
            ));
        }
        
        if self.weights_load_duration.as_millis() > target_ms as u128 {
            bottlenecks.push(format!(
                "Weights loading exceeded target: {}ms (target: {}ms)",
                self.weights_load_duration.as_millis(),
                target_ms
            ));
        }
        
        if self.init_duration.as_millis() > target_ms as u128 {
            bottlenecks.push(format!(
                "Model initialization exceeded target: {}ms (target: {}ms)",
                self.init_duration.as_millis(),
                target_ms
            ));
        }
        
        if self.total_duration.as_millis() > target_ms as u128 {
            bottlenecks.push(format!(
                "Total loading time exceeded target: {}ms (target: {}ms)",
                self.total_duration.as_millis(),
                target_ms
            ));
        }
        
        bottlenecks
    }
}

/// Profiler for model loading operations
pub struct ModelProfiler {
    start_time: Instant,
    config_start: Option<Instant>,
    weights_start: Option<Instant>,
    init_start: Option<Instant>,
    metrics: ProfileMetrics,
}

impl ModelProfiler {
    /// Create a new profiler
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            config_start: None,
            weights_start: None,
            init_start: None,
            metrics: ProfileMetrics::new(),
        }
    }
    
    /// Start profiling configuration loading
    pub fn start_config_load(&mut self) {
        self.config_start = Some(Instant::now());
        debug!("Starting config load profiling");
    }
    
    /// End profiling configuration loading
    pub fn end_config_load(&mut self) {
        if let Some(start) = self.config_start {
            self.metrics.config_load_duration = start.elapsed();
            debug!(
                "Config load completed in: {:?}",
                self.metrics.config_load_duration
            );
        }
    }
    
    /// Start profiling weights loading
    pub fn start_weights_load(&mut self) {
        self.weights_start = Some(Instant::now());
        debug!("Starting weights load profiling");
    }
    
    /// End profiling weights loading
    pub fn end_weights_load(&mut self) {
        if let Some(start) = self.weights_start {
            self.metrics.weights_load_duration = start.elapsed();
            debug!(
                "Weights load completed in: {:?}",
                self.metrics.weights_load_duration
            );
        }
    }
    
    /// Start profiling model initialization
    pub fn start_init(&mut self) {
        self.init_start = Some(Instant::now());
        debug!("Starting model init profiling");
    }
    
    /// End profiling model initialization
    pub fn end_init(&mut self) {
        if let Some(start) = self.init_start {
            self.metrics.init_duration = start.elapsed();
            debug!("Model init completed in: {:?}", self.metrics.init_duration);
        }
    }
    
    /// Complete profiling and return metrics
    pub fn complete(mut self) -> ProfileMetrics {
        self.metrics.total_duration = self.start_time.elapsed();
        
        info!("Model loading profiling completed:");
        info!("  Total duration: {:?}", self.metrics.total_duration);
        info!("  Config load: {:?}", self.metrics.config_load_duration);
        info!("  Weights load: {:?}", self.metrics.weights_load_duration);
        info!("  Init: {:?}", self.metrics.init_duration);
        
        let (config_pct, weights_pct, init_pct) = self.metrics.phase_percentages();
        info!("  Phase percentages: config {:.1}%, weights {:.1}%, init {:.1}%", 
              config_pct, weights_pct, init_pct);
        
        self.metrics
    }
    
    /// Get current memory usage (platform-specific)
    pub fn measure_memory_usage(&mut self) {
        #[cfg(target_os = "linux")]
        {
            if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
                for line in status.lines() {
                    if line.starts_with("VmRSS:") {
                        if let Some(kb_str) = line.split_whitespace().nth(1) {
                            if let Ok(kb) = kb_str.parse::<u64>() {
                                self.metrics.memory_usage_bytes = Some(kb * 1024);
                                info!("Memory usage: {} KB", kb);
                            }
                        }
                    }
                }
            }
        }
        
        #[cfg(target_os = "macos")]
        {
            // On macOS, we could use task_info but it's complex
            // For now, we'll skip this
            warn!("Memory profiling not yet implemented for macOS");
        }
        
        #[cfg(target_os = "windows")]
        {
            // On Windows, we could use GetProcessMemoryInfo
            // For now, we'll skip this
            warn!("Memory profiling not yet implemented for Windows");
        }
    }
}

impl Default for ModelProfiler {
    fn default() -> Self {
        Self::new()
    }
}

/// Run a profiled operation and return metrics
pub async fn profile_model_load<F, Fut>(operation: F) -> Result<ProfileMetrics>
where
    F: FnOnce(ModelProfiler) -> Fut,
    Fut: std::future::Future<Output = Result<()>>,
{
    let profiler = ModelProfiler::new();
    
    // Run the operation with the profiler
    operation(profiler).await?;
    
    // Note: The profiler should be returned from the operation
    // This is a simplified version - in practice, the operation should
    // return the profiler so we can call complete() on it
    warn!("profile_model_load called but profiler not returned from operation");
    
    Ok(ProfileMetrics::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_metrics_creation() {
        let metrics = ProfileMetrics::new();
        assert_eq!(metrics.total_duration, Duration::ZERO);
    }

    #[test]
    fn test_phase_percentages() {
        let mut metrics = ProfileMetrics::new();
        metrics.total_duration = Duration::from_millis(100);
        metrics.config_load_duration = Duration::from_millis(20);
        metrics.weights_load_duration = Duration::from_millis(50);
        metrics.init_duration = Duration::from_millis(30);
        
        let (config_pct, weights_pct, init_pct) = metrics.phase_percentages();
        assert!((config_pct - 20.0).abs() < 0.1);
        assert!((weights_pct - 50.0).abs() < 0.1);
        assert!((init_pct - 30.0).abs() < 0.1);
    }

    #[test]
    fn test_bottleneck_identification() {
        let mut metrics = ProfileMetrics::new();
        metrics.total_duration = Duration::from_millis(6000);
        metrics.config_load_duration = Duration::from_millis(1000);
        metrics.weights_load_duration = Duration::from_millis(4000);
        metrics.init_duration = Duration::from_millis(1000);
        
        let bottlenecks = metrics.identify_bottlenecks(5000);
        assert!(!bottlenecks.is_empty());
    }

    #[test]
    fn test_profiler_lifecycle() {
        let mut profiler = ModelProfiler::new();
        profiler.start_config_load();
        std::thread::sleep(Duration::from_millis(10));
        profiler.end_config_load();
        
        profiler.start_weights_load();
        std::thread::sleep(Duration::from_millis(20));
        profiler.end_weights_load();
        
        profiler.start_init();
        std::thread::sleep(Duration::from_millis(5));
        profiler.end_init();
        
        let metrics = profiler.complete();
        assert!(metrics.config_load_duration.as_millis() >= 10);
        assert!(metrics.weights_load_duration.as_millis() >= 20);
        assert!(metrics.init_duration.as_millis() >= 5);
    }
}
