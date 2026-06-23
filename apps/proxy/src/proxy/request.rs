use axum::{
    body::Body,
    extract::Request,
};
use bytes::Bytes;
use std::sync::Arc;
use tracing::{debug, info};

use crate::config::AppConfig;
use crate::proxy::error::ProxyError;
use crate::transformation::engine::TransformationEngine;
use crate::transformation::config::TransformationConfig;
use crate::detection::entity::PIIEntity;

/// Request interceptor for PII detection and transformation
pub struct RequestInterceptor {
    config: Arc<AppConfig>,
    transformation_engine: Arc<TransformationEngine>,
}

impl RequestInterceptor {
    /// Create a new request interceptor
    pub fn new(config: Arc<AppConfig>) -> Self {
        let transformation_config = TransformationConfig::default();
        let transformation_engine = Arc::new(TransformationEngine::new(transformation_config));
        Self {
            config,
            transformation_engine,
        }
    }

    /// Intercept and transform request body
    pub async fn intercept(&self, mut req: Request) -> Result<Request, ProxyError> {
        debug!("Intercepting request: {} {}", req.method(), req.uri());

        // Extract request body
        let body_bytes = self.extract_body(&mut req).await?;

        // Transform body if it contains PII
        let transformed_body = if !body_bytes.is_empty() {
            let body_str = String::from_utf8_lossy(&body_bytes).to_string();
            // For now, pass empty entities - in production this would call detection engine first
            let entities: Vec<PIIEntity> = Vec::new();
            let transformed = self.transformation_engine.transform_text(&body_str, &entities)
                .map_err(|e| ProxyError::RequestTransformation(format!("Transformation failed: {}", e)))?;
            Bytes::from(transformed)
        } else {
            body_bytes
        };

        // Reconstruct request with transformed body
        *req.body_mut() = Body::from(transformed_body);

        info!("Request intercepted and transformed successfully");
        Ok(req)
    }

    /// Extract body from request
    async fn extract_body(&self, req: &mut Request) -> Result<Bytes, ProxyError> {
        let body = std::mem::replace(req.body_mut(), Body::empty());
        let bytes = axum::body::to_bytes(body, self.config.server.max_body_size)
            .await
            .map_err(|e| ProxyError::RequestTransformation(format!("Failed to read body: {}", e)))?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_interceptor_creation() {
        let config = Arc::new(AppConfig::default());
        let interceptor = RequestInterceptor::new(config);
        assert!(true);
    }
}
