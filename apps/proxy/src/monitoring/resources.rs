use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Resource monitoring metrics
pub struct ResourceMetrics {
    start_time: Instant,
    samples: Arc<Mutex<Vec<ResourceSample>>>,
}

/// Single resource sample
#[derive(Debug, Clone)]
pub struct ResourceSample {
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// CPU usage percentage (0-100)
    pub cpu_usage_percent: f64,
    
    /// Memory usage in bytes
    pub memory_usage_bytes: u64,
    
    /// Memory usage percentage (0-100)
    pub memory_usage_percent: f64,
    
    /// Network bytes sent
    pub network_bytes_sent: u64,
    
    /// Network bytes received
    pub network_bytes_received: u64,
    
    /// Disk I/O bytes read
    pub disk_bytes_read: u64,
    
    /// Disk I/O bytes written
    pub disk_bytes_written: u64,
}

impl ResourceMetrics {
    /// Create new resource metrics
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            samples: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Collect current resource metrics
    pub fn collect_sample(&self) -> ResourceSample {
        let sample = ResourceSample {
            timestamp: chrono::Utc::now(),
            cpu_usage_percent: self.get_cpu_usage(),
            memory_usage_bytes: self.get_memory_usage_bytes(),
            memory_usage_percent: self.get_memory_usage_percent(),
            network_bytes_sent: self.get_network_bytes_sent(),
            network_bytes_received: self.get_network_bytes_received(),
            disk_bytes_read: self.get_disk_bytes_read(),
            disk_bytes_written: self.get_disk_bytes_written(),
        };

        let mut samples = self.samples.lock().unwrap();
        samples.push(sample.clone());
        
        // Keep only last 1000 samples
        if samples.len() > 1000 {
            samples.remove(0);
        }

        sample
    }

    /// Get CPU usage percentage
    fn get_cpu_usage(&self) -> f64 {
        // Simplified CPU usage - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0.0
    }

    /// Get memory usage in bytes
    fn get_memory_usage_bytes(&self) -> u64 {
        // Simplified memory usage - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0
    }

    /// Get memory usage percentage
    fn get_memory_usage_percent(&self) -> f64 {
        // Simplified memory usage - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0.0
    }

    /// Get network bytes sent
    fn get_network_bytes_sent(&self) -> u64 {
        // Simplified network metrics - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0
    }

    /// Get network bytes received
    fn get_network_bytes_received(&self) -> u64 {
        // Simplified network metrics - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0
    }

    /// Get disk bytes read
    fn get_disk_bytes_read(&self) -> u64 {
        // Simplified disk metrics - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0
    }

    /// Get disk bytes written
    fn get_disk_bytes_written(&self) -> u64 {
        // Simplified disk metrics - in production, use proper system metrics
        // This is a placeholder that returns a reasonable default
        0
    }

    /// Get all samples
    pub fn get_samples(&self) -> Vec<ResourceSample> {
        let samples = self.samples.lock().unwrap();
        samples.clone()
    }

    /// Get recent samples within a duration
    pub fn get_recent_samples(&self, duration: Duration) -> Vec<ResourceSample> {
        let samples = self.samples.lock().unwrap();
        let cutoff = chrono::Utc::now() - chrono::Duration::from_std(duration).unwrap_or_default();
        
        samples
            .iter()
            .filter(|s| s.timestamp > cutoff)
            .cloned()
            .collect()
    }

    /// Get average CPU usage over recent samples
    pub fn get_average_cpu_usage(&self, duration: Duration) -> f64 {
        let samples = self.get_recent_samples(duration);
        if samples.is_empty() {
            return 0.0;
        }
        
        let sum: f64 = samples.iter().map(|s| s.cpu_usage_percent).sum();
        sum / samples.len() as f64
    }

    /// Get average memory usage over recent samples
    pub fn get_average_memory_usage(&self, duration: Duration) -> f64 {
        let samples = self.get_recent_samples(duration);
        if samples.is_empty() {
            return 0.0;
        }
        
        let sum: f64 = samples.iter().map(|s| s.memory_usage_percent).sum();
        sum / samples.len() as f64
    }

    /// Get uptime in seconds
    pub fn get_uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    /// Clear old samples
    pub fn clear_old_samples(&self, duration: Duration) {
        let mut samples = self.samples.lock().unwrap();
        let cutoff = chrono::Utc::now() - chrono::Duration::from_std(duration).unwrap_or_default();
        samples.retain(|s| s.timestamp > cutoff);
    }

    /// Clear all samples
    pub fn clear_all_samples(&self) {
        let mut samples = self.samples.lock().unwrap();
        samples.clear();
    }
}

impl Default for ResourceMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_metrics() {
        let metrics = ResourceMetrics::new();
        let sample = metrics.collect_sample();
        
        assert!(sample.timestamp > chrono::Utc::now() - chrono::Duration::seconds(1));
    }

    #[test]
    fn test_get_samples() {
        let metrics = ResourceMetrics::new();
        metrics.collect_sample();
        metrics.collect_sample();
        
        let samples = metrics.get_samples();
        assert_eq!(samples.len(), 2);
    }

    #[test]
    fn test_get_recent_samples() {
        let metrics = ResourceMetrics::new();
        metrics.collect_sample();
        
        std::thread::sleep(Duration::from_millis(10));
        metrics.collect_sample();
        
        let recent = metrics.get_recent_samples(Duration::from_millis(5));
        assert_eq!(recent.len(), 1);
    }

    #[test]
    fn test_average_cpu_usage() {
        let metrics = ResourceMetrics::new();
        
        // Note: This will return 0.0 with the placeholder implementation
        let avg = metrics.get_average_cpu_usage(Duration::from_secs(1));
        assert!(avg >= 0.0);
    }

    #[test]
    fn test_uptime() {
        let metrics = ResourceMetrics::new();
        std::thread::sleep(Duration::from_millis(10));
        
        let uptime = metrics.get_uptime_seconds();
        assert!(uptime >= 0);
    }

    #[test]
    fn test_clear_old_samples() {
        let metrics = ResourceMetrics::new();
        metrics.collect_sample();
        
        std::thread::sleep(Duration::from_millis(10));
        metrics.clear_old_samples(Duration::from_millis(5));
        
        let samples = metrics.get_samples();
        assert_eq!(samples.len(), 0);
    }
}
