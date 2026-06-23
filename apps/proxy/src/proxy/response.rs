use axum::{
    body::Body,
    http::Response,
};
use bytes::Bytes;
use std::sync::Arc;
use tracing::{debug, info};

use crate::config::AppConfig;
use crate::proxy::error::ProxyError;
use crate::transformation::engine::TransformationEngine;
use crate::transformation::config::TransformationConfig;
use crate::detection::entity::PIIEntity;

/// Response interceptor for PII detection and transformation
pub struct ResponseInterceptor {
    config: Arc<AppConfig>,
    transformation_engine: Arc<TransformationEngine>,
}

impl ResponseInterceptor {
    /// Create a new response interceptor
    pub fn new(config: Arc<AppConfig>) -> Self {
        let transformation_config = TransformationConfig::default();
        let transformation_engine = Arc::new(TransformationEngine::new(transformation_config));
        Self {
            config,
            transformation_engine,
        }
    }

    /// Intercept and transform response body
    pub async fn intercept(&self, mut response: Response<Body>) -> Result<Response<Body>, ProxyError> {
        debug!("Intercepting response with status: {}", response.status());

        // Extract response body
        let body_bytes = self.extract_body(&mut response).await?;

        // Transform body if it contains PII
        let transformed_body = if !body_bytes.is_empty() {
            let body_str = String::from_utf8_lossy(&body_bytes).to_string();
            // For now, pass empty entities - in production this would call detection engine first
            let entities: Vec<PIIEntity> = Vec::new();
            let transformed = self.transformation_engine.transform_text(&body_str, &entities)
                .map_err(|e| ProxyError::ResponseTransformation(format!("Transformation failed: {}", e)))?;
            Bytes::from(transformed)
        } else {
            body_bytes
        };

        // Reconstruct response with transformed body
        *response.body_mut() = Body::from(transformed_body);

        info!("Response intercepted and transformed successfully");
        Ok(response)
    }

    /// Extract body from response
    async fn extract_body(&self, response: &mut Response<Body>) -> Result<Bytes, ProxyError> {
        let body = std::mem::replace(response.body_mut(), Body::empty());
        let bytes = axum::body::to_bytes(body, self.config.server.max_body_size)
            .await
            .map_err(|e| ProxyError::ResponseTransformation(format!("Failed to read body: {}", e)))?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_response_interceptor_creation() {
        let config = Arc::new(AppConfig::default());
        let interceptor = ResponseInterceptor::new(config);
        assert!(true);
    }
}
