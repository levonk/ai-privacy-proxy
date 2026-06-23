use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;

/// Proxy-specific errors
#[derive(Error, Debug)]
pub enum ProxyError {
    #[error("Request transformation failed: {0}")]
    RequestTransformation(String),

    #[error("Response transformation failed: {0}")]
    ResponseTransformation(String),

    #[error("Upstream request failed: {0}")]
    UpstreamRequest(String),

    #[error("Connection pool error: {0}")]
    ConnectionPool(String),

    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] hyper::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

// Implement From<String> for convenience
impl From<String> for ProxyError {
    fn from(s: String) -> Self {
        ProxyError::Internal(s)
    }
}

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            ProxyError::RequestTransformation(msg) => (StatusCode::BAD_REQUEST, msg),
            ProxyError::ResponseTransformation(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ProxyError::UpstreamRequest(msg) => (StatusCode::BAD_GATEWAY, msg),
            ProxyError::ConnectionPool(msg) => (StatusCode::SERVICE_UNAVAILABLE, msg),
            ProxyError::Configuration(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ProxyError::Io(msg) => (StatusCode::INTERNAL_SERVER_ERROR, &msg.to_string()),
            ProxyError::Http(msg) => (StatusCode::BAD_GATEWAY, &msg.to_string()),
            ProxyError::Json(msg) => (StatusCode::BAD_REQUEST, &msg.to_string()),
            ProxyError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(serde_json::json!({
            "error": message,
        }));

        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_error_display() {
        let error = ProxyError::RequestTransformation("test".to_string());
        assert_eq!(error.to_string(), "Request transformation failed: test");
    }
}
