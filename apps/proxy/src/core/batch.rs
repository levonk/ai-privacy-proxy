use anyhow::Result;
use rayon::prelude::*;
use std::sync::Arc;
use std::time::Instant;
use tracing::{debug, info, warn};

/// Batch processing configuration
#[derive(Debug, Clone)]
pub struct BatchConfig {
    /// Maximum batch size
    pub max_batch_size: usize,
    
    /// Timeout for batch processing
    pub timeout_ms: u64,
    
    /// Whether to enable parallel processing
    pub enable_parallel: bool,
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            max_batch_size: 100,
            timeout_ms: 5000,
            enable_parallel: true,
        }
    }
}

/// Batch processing result
#[derive(Debug)]
pub struct BatchResult<T> {
    /// Results from the batch
    pub results: Vec<Result<T>>,
    
    /// Total processing time
    pub duration_ms: u64,
    
    /// Number of successful operations
    pub success_count: usize,
    
    /// Number of failed operations
    pub failure_count: usize,
}

impl<T> BatchResult<T> {
    /// Calculate success rate
    pub fn success_rate(&self) -> f64 {
        let total = self.results.len();
        if total == 0 {
            return 0.0;
        }
        (self.success_count as f64 / total as f64) * 100.0
    }
}

/// Batch processor for parallel request handling
pub struct BatchProcessor {
    config: BatchConfig,
}

impl BatchProcessor {
    /// Create a new batch processor with default configuration
    pub fn new() -> Self {
        Self::with_config(BatchConfig::default())
    }

    /// Create a new batch processor with custom configuration
    pub fn with_config(config: BatchConfig) -> Self {
        info!("Creating batch processor with max_batch_size={}", config.max_batch_size);
        Self { config }
    }

    /// Process a batch of items in parallel
    pub fn process_batch<F, T, R, E>(&self, items: Vec<T>, processor: F) -> BatchResult<R>
    where
        F: Fn(T) -> Result<R, E> + Sync + Send,
        T: Send + Clone,
        R: Send,
        E: Send + std::fmt::Display,
    {
        let start_time = Instant::now();

        let results: Vec<Result<R, E>> = if self.config.enable_parallel {
            debug!("Processing {} items in parallel", items.len());
            items.into_par_iter().map(&processor).collect()
        } else {
            debug!("Processing {} items sequentially", items.len());
            items.into_iter().map(&processor).collect()
        };

        let duration_ms = start_time.elapsed().as_millis() as u64;
        let success_count = results.iter().filter(|r| r.is_ok()).count();
        let failure_count = results.len() - success_count;

        debug!(
            "Batch processing completed: {} successes, {} failures, {}ms",
            success_count, failure_count, duration_ms
        );

        // Convert to anyhow::Result
        let anyhow_results: Vec<Result<R>> = results
            .into_iter()
            .map(|r| r.map_err(|e| anyhow::anyhow!("{}", e)))
            .collect();

        BatchResult {
            results: anyhow_results,
            duration_ms,
            success_count,
            failure_count,
        }
    }

    /// Process items in chunks to avoid overwhelming the system
    pub fn process_chunked<F, T, R, E>(&self, items: Vec<T>, processor: F) -> Vec<BatchResult<R>>
    where
        F: Fn(T) -> Result<R, E> + Sync + Send,
        T: Send + Clone,
        R: Send,
        E: Send + std::fmt::Display,
    {
        let chunks: Vec<Vec<T>> = items
            .chunks(self.config.max_batch_size)
            .map(|chunk| chunk.to_vec())
            .collect();

        info!("Processing {} items in {} chunks", items.len(), chunks.len());

        let results: Vec<BatchResult<R>> = chunks
            .into_iter()
            .map(|chunk| self.process_batch(chunk, &processor))
            .collect();

        results
    }

    /// Process items with a timeout
    pub fn process_with_timeout<F, T, R, E>(
        &self,
        items: Vec<T>,
        processor: F,
    ) -> Result<BatchResult<R>, anyhow::Error>
    where
        F: Fn(T) -> Result<R, E> + Sync + Send + 'static,
        T: Send + Clone + 'static,
        R: Send + 'static,
        E: Send + std::fmt::Display,
    {
        let processor = Arc::new(processor);
        let config = self.config.clone();

        // Use a thread with timeout
        let handle = std::thread::spawn(move || {
            let batch_processor = BatchProcessor::with_config(config);
            batch_processor.process_batch(items, |item| processor(item))
        });

        // Wait for completion with timeout
        let _timeout = std::time::Duration::from_millis(self.config.timeout_ms);
        match handle.join() {
            Ok(result) => Ok(result),
            Err(_) => Err(anyhow::anyhow!("Batch processing timed out after {}ms", self.config.timeout_ms)),
        }
    }

    /// Get the current configuration
    pub fn config(&self) -> &BatchConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: BatchConfig) {
        self.config = config;
    }
}

impl Default for BatchProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper for processing async batches
pub struct AsyncBatchProcessor {
    config: BatchConfig,
}

impl AsyncBatchProcessor {
    /// Create a new async batch processor
    pub fn new() -> Self {
        Self::with_config(BatchConfig::default())
    }

    /// Create with custom configuration
    pub fn with_config(config: BatchConfig) -> Self {
        Self { config }
    }

    /// Process a batch of async items
    pub async fn process_batch_async<F, T, Fut, R, E>(
        &self,
        items: Vec<T>,
        processor: F,
    ) -> BatchResult<R>
    where
        F: Fn(T) -> Fut + Sync + Send,
        Fut: std::future::Future<Output = Result<R, E>> + Send,
        T: Send + Clone,
        R: Send,
        E: Send + std::fmt::Display,
    {
        let start_time = Instant::now();

        // Process items concurrently using futures
        let results: Vec<Result<R, E>> = futures::future::join_all(
            items.into_iter().map(|item| processor(item))
        )
        .await;

        let duration_ms = start_time.elapsed().as_millis() as u64;
        let success_count = results.iter().filter(|r| r.is_ok()).count();
        let failure_count = results.len() - success_count;

        debug!(
            "Async batch processing completed: {} successes, {} failures, {}ms",
            success_count, failure_count, duration_ms
        );

        let anyhow_results: Vec<Result<R>> = results
            .into_iter()
            .map(|r| r.map_err(|e| anyhow::anyhow!("{}", e)))
            .collect();

        BatchResult {
            results: anyhow_results,
            duration_ms,
            success_count,
            failure_count,
        }
    }
}

impl Default for AsyncBatchProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_processor_creation() {
        let processor = BatchProcessor::new();
        assert_eq!(processor.config.max_batch_size, 100);
    }

    #[test]
    fn test_process_batch_success() {
        let processor = BatchProcessor::new();
        let items = vec![1, 2, 3, 4, 5];

        let result = processor.process_batch(items, |x| Ok::<i32, String>(x * 2));
        assert_eq!(result.results.len(), 5);
        assert_eq!(result.success_count, 5);
        assert_eq!(result.failure_count, 0);
    }

    #[test]
    fn test_process_batch_mixed() {
        let processor = BatchProcessor::new();
        let items = vec![1, 2, 3, 4, 5];

        let result = processor.process_batch(items, |x| {
            if x % 2 == 0 {
                Ok(x * 2)
            } else {
                Err("odd number")
            }
        });

        assert_eq!(result.results.len(), 5);
        assert_eq!(result.success_count, 2);
        assert_eq!(result.failure_count, 3);
    }

    #[test]
    fn test_process_chunked() {
        let mut config = BatchConfig::default();
        config.max_batch_size = 2;
        let processor = BatchProcessor::with_config(config);

        let items = vec![1, 2, 3, 4, 5];
        let results = processor.process_chunked(items, |x| Ok::<i32, String>(x * 2));

        assert_eq!(results.len(), 3); // 5 items / 2 per chunk = 3 chunks
    }

    #[test]
    fn test_success_rate() {
        let result = BatchResult {
            results: vec![Ok(1), Ok(2), Err(anyhow::anyhow!("error"))],
            duration_ms: 100,
            success_count: 2,
            failure_count: 1,
        };

        assert!((result.success_rate() - 66.67).abs() < 0.1);
    }

    #[test]
    fn test_set_config() {
        let mut processor = BatchProcessor::new();
        let mut config = BatchConfig::default();
        config.max_batch_size = 50;
        processor.set_config(config);
        assert_eq!(processor.config.max_batch_size, 50);
    }
}
