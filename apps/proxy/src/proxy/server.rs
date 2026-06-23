use axum::{
    Router,
    extract::{Request, State},
    response::Response,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing::info;

use crate::config::AppConfig;
use crate::proxy::request::RequestInterceptor;
use crate::proxy::response::ResponseInterceptor;
use crate::proxy::forward::Forwarder;
use crate::proxy::health::health_handler;
use crate::proxy::metrics::metrics_handler;
use crate::proxy::error::ProxyError;

/// HTTP proxy server state
#[derive(Clone)]
pub struct ProxyState {
    pub config: Arc<AppConfig>,
    pub request_interceptor: Arc<RequestInterceptor>,
    pub response_interceptor: Arc<ResponseInterceptor>,
    pub forwarder: Arc<Forwarder>,
}

/// HTTP proxy server
pub struct ProxyServer {
    state: ProxyState,
    router: Router,
}

impl ProxyServer {
    /// Create a new proxy server
    pub fn new(config: AppConfig) -> Self {
        let config = Arc::new(config);
        let request_interceptor = Arc::new(RequestInterceptor::new(config.clone()));
        let response_interceptor = Arc::new(ResponseInterceptor::new(config.clone()));
        let forwarder = Arc::new(Forwarder::new(config.clone()));

        let state = ProxyState {
            config: config.clone(),
            request_interceptor,
            response_interceptor,
            forwarder,
        };

        let router = Self::create_router(state.clone());

        Self { state, router }
    }

    /// Create the router with all routes
    fn create_router(state: ProxyState) -> Router {
        Router::new()
            .route("/health", axum::routing::get(health_handler))
            .route("/metrics", axum::routing::get(metrics_handler))
            .route("/", axum::routing::any(proxy_handler))
            .route("/*path", axum::routing::any(proxy_handler))
            .with_state(state)
            .layer(
                tower::ServiceBuilder::new()
                    .layer(tower_http::trace::TraceLayer::new_for_http())
                    .layer(
                        tower_http::cors::CorsLayer::new()
                            .allow_origin(tower_http::cors::Any)
                            .allow_methods([axum::http::Method::GET, axum::http::Method::POST, axum::http::Method::PUT, axum::http::Method::DELETE, axum::http::Method::PATCH])
                            .allow_headers(tower_http::cors::Any)
                    )
            )
    }

    /// Get the router
    pub fn router(&self) -> Router {
        self.router.clone()
    }

    /// Get the server state
    pub fn state(&self) -> &ProxyState {
        &self.state
    }
}

/// Main proxy handler that intercepts and forwards requests
async fn proxy_handler(
    State(state): State<ProxyState>,
    req: Request,
) -> Result<Response, ProxyError> {
    info!("Received request: {} {}", req.method(), req.uri());

    // Intercept and transform request
    let transformed_req = state.request_interceptor.intercept(req).await?;

    // Forward to upstream
    let response = state.forwarder.forward(transformed_req).await?;

    // Intercept and transform response
    let transformed_response = state.response_interceptor.intercept(response).await?;

    Ok(transformed_response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_server_creation() {
        let config = AppConfig::default();
        let server = ProxyServer::new(config);
        // Basic test to ensure server creation doesn't panic
        assert!(true);
    }
}
