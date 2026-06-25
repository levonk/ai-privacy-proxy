use anyhow::Result;
use futures::stream::{self, StreamExt};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tracing::{debug, info, warn};

/// Async processing configuration
#[derive(Debug, Clone)]
pub struct AsyncConfig {
    /// Maximum concurrent operations
    pub max_concurrent: usize,
    
    /// Timeout for individual operations
    pub operation_timeout_ms: u64,
    
    /// Whether to enable timeout
    pub enable_timeout: bool,
}

impl Default for AsyncConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 10,
            operation_timeout_ms: 5000,
            enable_timeout: true,
        }
    }
}

/// Async processor for improved concurrency
pub struct AsyncProcessor {
    config: AsyncConfig,
    semaphore: Arc<Semaphore>,
}

impl AsyncProcessor {
    /// Create a new async processor
    pub fn new(config: AsyncConfig) -> Self {
        info!("Creating async processor with max_concurrent={}", config.max_concurrent);
        Self {
            semaphore: Arc::new(Semaphore::new(config.max_concurrent)),
            config,
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(AsyncConfig::default())
    }

    /// Process items concurrently with semaphore limiting
    pub async fn process_concurrent<F, T, R, E>(
        &self,
        items: Vec<T>,
        processor: F,
    ) -> Vec<Result<R>>
    where
        F: Fn(T) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<R, E>> + Send>> + Send + Sync + 'static,
        T: Send,
        R: Send,
        E: Send + std::fmt::Display,
    {
        let start_time = Instant::now();
        let semaphore = self.semaphore.clone();
        let enable_timeout = self.config.enable_timeout;
        let timeout = Duration::from_millis(self.config.operation_timeout_ms);
        let processor = Arc::new(processor);

        let results: Vec<Result<R>> = stream::iter(items)
            .map(move |item| {
                let semaphore = semaphore.clone();
                let processor = processor.clone();
                async move {
                    let _permit = semaphore.acquire().await.unwrap();
                    
                    let future = processor(item);
                    
                    if enable_timeout {
                        match tokio::time::timeout(timeout, future).await {
                            Ok(result) => result.map_err(|e| anyhow::anyhow!("{}", e)),
                            Err(_) => Err(anyhow::anyhow!("Operation timed out after {}ms", timeout.as_millis())),
                        }
                    } else {
                        future.await.map_err(|e| anyhow::anyhow!("{}", e))
                    }
                }
            })
            .buffer_unordered(self.config.max_concurrent)
            .collect()
            .await;

        let duration_ms = start_time.elapsed().as_millis();
        let success_count = results.iter().filter(|r| r.is_ok()).count();
        
        debug!(
            "Concurrent processing completed: {} successes, {} failures, {}ms",
            success_count,
            results.len() - success_count,
            duration_ms
        );

        results
    }

    /// Process items as a stream with backpressure control
    pub async fn process_stream<F, T, R, E>(
        &self,
        items: impl futures::Stream<Item = T> + Send,
        processor: F,
    ) -> impl futures::Stream<Item = Result<R>>
    where
        F: Fn(T) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<R, E>> + Send>> + Send + Sync + 'static,
        T: Send,
        R: Send,
        E: Send + std::fmt::Display,
    {
        let semaphore = self.semaphore.clone();
        let enable_timeout = self.config.enable_timeout;
        let timeout = Duration::from_millis(self.config.operation_timeout_ms);
        let processor = Arc::new(processor);

        items.map(move |item| {
            let semaphore = semaphore.clone();
            let processor = processor.clone();
            async move {
                let _permit = semaphore.acquire().await.unwrap();
                
                let future = processor(item);
                
                if enable_timeout {
                    match tokio::time::timeout(timeout, future).await {
                        Ok(result) => result.map_err(|e| anyhow::anyhow!("{}", e)),
                        Err(_) => Err(anyhow::anyhow!("Operation timed out after {}ms", timeout.as_millis())),
                    }
                } else {
                    future.await.map_err(|e| anyhow::anyhow!("{}", e))
                }
            }
        })
        .buffer_unordered(self.config.max_concurrent)
    }

    /// Process items with a timeout for the entire batch
    pub async fn process_with_timeout<F, T, R, E>(
        &self,
        items: Vec<T>,
        processor: F,
        timeout: Duration,
    ) -> Result<Vec<Result<R>>>
    where
        F: Fn(T) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<R, E>> + Send>> + Send + Sync + 'static,
        T: Send,
        R: Send,
        E: Send + std::fmt::Display,
    {
        tokio::time::timeout(timeout, self.process_concurrent(items, processor))
            .await
            .map_err(|_| anyhow::anyhow!("Batch processing timed out after {}ms", timeout.as_millis()))
    }

    /// Get the current configuration
    pub fn config(&self) -> &AsyncConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: AsyncConfig) {
        self.config = config;
        // Note: Semaphore would need to be recreated if max_concurrent changes
        warn!("Configuration updated - semaphore limit change requires recreation");
    }

    /// Get the number of available permits
    pub fn available_permits(&self) -> usize {
        self.semaphore.available_permits()
    }
}

impl Default for AsyncProcessor {
    fn default() -> Self {
        Self::with_default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_processor_creation() {
        let processor = AsyncProcessor::with_default_config();
        assert_eq!(processor.config.max_concurrent, 10);
    }

    #[tokio::test]
    async fn test_process_concurrent() {
        let processor = AsyncProcessor::with_default_config();
        let items = vec![1, 2, 3, 4, 5];

        let results = processor
            .process_concurrent(items, |x| {
                Box::pin(async move { Ok::<i32, String>(x * 2) })
            })
            .await;

        assert_eq!(results.len(), 5);
        assert!(results.iter().all(|r| r.is_ok()));
    }

    #[tokio::test]
    async fn test_process_concurrent_with_errors() {
        let processor = AsyncProcessor::with_default_config();
        let items = vec![1, 2, 3, 4, 5];

        let results = processor
            .process_concurrent(items, |x| {
                Box::pin(async move {
                    if x % 2 == 0 {
                        Ok(x * 2)
                    } else {
                        Err("odd number")
                    }
                })
            })
            .await;

        assert_eq!(results.len(), 5);
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 2);
    }

    #[tokio::test]
    async fn test_available_permits() {
        let processor = AsyncProcessor::with_default_config();
        assert_eq!(processor.available_permits(), 10);
    }

    #[tokio::test]
    async fn test_process_with_timeout() {
        let processor = AsyncProcessor::with_default_config();
        let items = vec![1, 2, 3];

        let result = processor
            .process_with_timeout(
                items,
                |x| Box::pin(async move { Ok::<i32, String>(x * 2) }),
                Duration::from_millis(100),
            )
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 3);
    }
}
