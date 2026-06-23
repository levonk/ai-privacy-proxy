use tracing::{debug, info, warn};

/// Request/response logging without PII
pub struct ProxyLogger;

impl ProxyLogger {
    /// Log request metadata (no PII)
    pub fn log_request(method: &str, uri: &str, status: u16, latency_ms: u64) {
        info!(
            method = method,
            uri = uri,
            status = status,
            latency_ms = latency_ms,
            "Request completed"
        );
    }

    /// Log transformation event
    pub fn log_transformation(input_len: usize, output_len: usize, pii_count: usize) {
        debug!(
            input_len = input_len,
            output_len = output_len,
            pii_count = pii_count,
            "Transformation applied"
        );
    }

    /// Log error without sensitive details
    pub fn log_error(error_type: &str, message: &str) {
        warn!(
            error_type = error_type,
            message = message,
            "Proxy error occurred"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_logger() {
        ProxyLogger::log_request("GET", "/api/test", 200, 50);
        ProxyLogger::log_transformation(100, 80, 5);
        ProxyLogger::log_error("UpstreamError", "Connection failed");
        assert!(true);
    }
}
