use axum::{
    Router,
    http::Method,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};

/// Web framework setup using Axum
pub fn create_framework_router() -> Router {
    Router::new()
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin(tower_http::cors::Any)
                        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
                        .allow_headers(tower_http::cors::Any)
                )
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_framework_router() {
        let router = create_framework_router();
        // Basic test to ensure router creation doesn't panic
        assert!(true);
    }
}
