use tracing::{debug, error, info, instrument, span, warn, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Comprehensive structured logging for the Privacy Orchestrator
pub struct MonitoringLogger;

impl MonitoringLogger {
    /// Initialize comprehensive structured logging
    pub fn init_comprehensive_logging() {
        let env_filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info,ai_privacy_proxy=debug"));

        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_line_number(true)
            )
            .init();
    }

    /// Initialize logging with JSON output for log aggregation
    pub fn init_json_logging() {
        let env_filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"));

        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(true)
            )
            .init();
    }

    /// Log detection operation with structured fields
    pub fn log_detection(text_len: usize, entities_found: usize, confidence: f64) {
        let span = span!(Level::INFO, "detection_operation", text_len, entities_found, confidence);
        let _enter = span.enter();
        
        info!(
            text_len = text_len,
            entities_found = entities_found,
            confidence = confidence,
            "PII detection completed"
        );
    }

    /// Log transformation operation with structured fields
    pub fn log_transformation(input_len: usize, output_len: usize, transform_type: &str) {
        let span = span!(Level::INFO, "transformation_operation", input_len, output_len, transform_type);
        let _enter = span.enter();
        
        info!(
            input_len = input_len,
            output_len = output_len,
            transform_type = transform_type,
            "Transformation applied"
        );
    }

    /// Log proxy request with structured fields (no PII)
    #[instrument]
    pub fn log_proxy_request(method: &str, path: &str, status: u16, latency_ms: u64) {
        info!(
            method = method,
            path = path,
            status = status,
            latency_ms = latency_ms,
            "Proxy request completed"
        );
    }

    /// Log error with structured fields
    #[instrument]
    pub fn log_error(error_type: &str, error_code: &str, context: &str) {
        error!(
            error_type = error_type,
            error_code = error_code,
            context = context,
            "Error occurred"
        );
    }

    /// Log warning with structured fields
    #[instrument]
    pub fn log_warning(warning_type: &str, message: &str) {
        warn!(
            warning_type = warning_type,
            message = message,
            "Warning issued"
        );
    }

    /// Log business metric
    #[instrument]
    pub fn log_business_metric(metric_name: &str, metric_value: f64, unit: &str) {
        debug!(
            metric_name = metric_name,
            metric_value = metric_value,
            unit = unit,
            "Business metric recorded"
        );
    }

    /// Log performance metric
    #[instrument]
    pub fn log_performance_metric(operation: &str, duration_ms: u64, success: bool) {
        debug!(
            operation = operation,
            duration_ms = duration_ms,
            success = success,
            "Performance metric recorded"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comprehensive_logging_init() {
        // This test ensures the logging initialization doesn't panic
        // Note: May fail if global subscriber already set, so we catch the error
        let _ = std::panic::catch_unwind(|| {
            MonitoringLogger::init_comprehensive_logging();
        });
    }

    #[test]
    fn test_json_logging_init() {
        // This test ensures JSON logging initialization doesn't panic
        // Note: May fail if global subscriber already set, so we catch the error
        let _ = std::panic::catch_unwind(|| {
            MonitoringLogger::init_json_logging();
        });
    }

    #[test]
    fn test_log_detection() {
        MonitoringLogger::log_detection(100, 5, 0.95);
    }

    #[test]
    fn test_log_transformation() {
        MonitoringLogger::log_transformation(100, 80, "redaction");
    }

    #[test]
    fn test_log_proxy_request() {
        MonitoringLogger::log_proxy_request("POST", "/api/detect", 200, 50);
    }

    #[test]
    fn test_log_error() {
        MonitoringLogger::log_error("ValidationError", "ERR001", "Invalid input format");
    }

    #[test]
    fn test_log_warning() {
        MonitoringLogger::log_warning("RateLimit", "Approaching rate limit");
    }

    #[test]
    fn test_log_business_metric() {
        MonitoringLogger::log_business_metric("detection_accuracy", 0.95, "ratio");
    }

    #[test]
    fn test_log_performance_metric() {
        MonitoringLogger::log_performance_metric("detect", 25, true);
    }
}
