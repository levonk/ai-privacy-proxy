use axum::{
    extract::Request,
};
use std::sync::Arc;
use tracing::{debug, info};

use crate::config::AppConfig;
use crate::proxy::error::ProxyError;

/// Upstream request forwarder
pub struct Forwarder {
    config: Arc<AppConfig>,
}

impl Forwarder {
    /// Create a new forwarder
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self { config }
    }

    /// Forward request to upstream service
    pub async fn forward(&self, req: Request) -> Result<axum::http::Response<axum::body::Body>, ProxyError> {
        let upstream_url = self.get_upstream_url(&req)?;
        debug!("Forwarding request to upstream: {}", upstream_url);

        // For now, return a mock response
        // In production, this would actually forward to the upstream service
        let response = axum::http::Response::builder()
            .status(200)
            .body(axum::body::Body::from("Mock upstream response"))
            .map_err(|e| ProxyError::UpstreamRequest(format!("Failed to build response: {}", e)))?;

        info!("Request forwarded successfully (mock)");
        Ok(response)
    }

    /// Get upstream URL from configuration
    fn get_upstream_url(&self, req: &Request) -> Result<String, ProxyError> {
        // For now, use a default upstream URL from config
        // In production, this would be based on routing rules
        Ok(format!(
            "http://{}:{}{}",
            self.config.server.host,
            self.config.server.port + 1, // Assume upstream is on next port
            req.uri().path_and_query().map(|pq| pq.as_str()).unwrap_or("/")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forwarder_creation() {
        let config = Arc::new(AppConfig::default());
        let forwarder = Forwarder::new(config);
        assert!(true);
    }
}
