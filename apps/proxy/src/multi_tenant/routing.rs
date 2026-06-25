use crate::multi_tenant::context::{ContextError, ContextManager};
use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{TenantConfig, TenantContext, TenantId};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during routing operations
#[derive(Debug, Error)]
pub enum RoutingError {
    #[error("No tenant identifier found in request")]
    NoTenantIdentifier,
    
    #[error("Invalid tenant identifier: {0}")]
    InvalidTenantIdentifier(String),
    
    #[error("Tenant not found: {0}")]
    TenantNotFound(String),
    
    #[error("Context error: {0}")]
    ContextError(#[from] ContextError),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Routing configuration error: {0}")]
    ConfigError(String),
}

/// Result type for routing operations
pub type RoutingResult<T> = Result<T, RoutingError>;

/// Strategy for identifying the tenant from a request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutingStrategy {
    /// Use subdomain (e.g., tenant.example.com)
    Subdomain,
    /// Use request header (e.g., X-Tenant-ID)
    Header,
    /// Use URL path (e.g., /tenant/123/...)
    Path,
    /// Use query parameter (e.g., ?tenant=123)
    Query,
    /// Use API key from header
    ApiKey,
}

/// Tenant routing configuration
#[derive(Debug, Clone)]
pub struct RoutingConfig {
    /// Primary routing strategy
    pub primary_strategy: RoutingStrategy,
    
    /// Fallback strategies (tried in order if primary fails)
    pub fallback_strategies: Vec<RoutingStrategy>,
    
    /// Header name for header-based routing
    pub header_name: Option<String>,
    
    /// Query parameter name for query-based routing
    pub query_param: Option<String>,
    
    /// Path prefix for path-based routing
    pub path_prefix: Option<String>,
    
    /// API key header name for API key-based routing
    pub api_key_header: Option<String>,
}

impl Default for RoutingConfig {
    fn default() -> Self {
        RoutingConfig {
            primary_strategy: RoutingStrategy::Header,
            fallback_strategies: vec![RoutingStrategy::Subdomain, RoutingStrategy::Query],
            header_name: Some("X-Tenant-ID".to_string()),
            query_param: Some("tenant".to_string()),
            path_prefix: Some("/tenant".to_string()),
            api_key_header: Some("X-API-Key".to_string()),
        }
    }
}

/// Request information for routing
#[derive(Debug, Clone)]
pub struct RequestInfo {
    /// Request host (e.g., "tenant.example.com")
    pub host: String,
    
    /// Request headers
    pub headers: Vec<(String, String)>,
    
    /// Request path (e.g., "/api/v1/transform")
    pub path: String,
    
    /// Query parameters
    pub query_params: Vec<(String, String)>,
    
    /// Request method
    pub method: String,
}

impl RequestInfo {
    /// Create a new request info
    pub fn new(
        host: String,
        headers: Vec<(String, String)>,
        path: String,
        query_params: Vec<(String, String)>,
        method: String,
    ) -> Self {
        RequestInfo {
            host,
            headers,
            path,
            query_params,
            method,
        }
    }

    /// Get a header value by name (case-insensitive)
    pub fn get_header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(k, _)| k.to_lowercase() == name.to_lowercase())
            .map(|(_, v)| v.clone())
    }

    /// Get a query parameter value by name
    pub fn get_query_param(&self, name: &str) -> Option<String> {
        self.query_params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }

    /// Extract subdomain from host
    pub fn extract_subdomain(&self) -> Option<String> {
        let parts: Vec<&str> = self.host.split('.').collect();
        if parts.len() >= 2 {
            Some(parts[0].to_string())
        } else {
            None
        }
    }
}

/// Tenant router
pub struct TenantRouter {
    storage: TenantStorage,
    context_manager: ContextManager,
    config: RoutingConfig,
}

impl TenantRouter {
    /// Create a new tenant router
    pub fn new(
        storage: TenantStorage,
        context_manager: ContextManager,
        config: RoutingConfig,
    ) -> Self {
        TenantRouter {
            storage,
            context_manager,
            config,
        }
    }

    /// Create with default configuration
    pub fn with_defaults(storage: TenantStorage, context_manager: ContextManager) -> Self {
        TenantRouter {
            storage,
            context_manager,
            config: RoutingConfig::default(),
        }
    }

    /// Route a request to the appropriate tenant context
    pub fn route_request(&self, request: &RequestInfo) -> RoutingResult<TenantContext> {
        // Try primary strategy first
        if let Some(context) = self.try_strategy(request, self.config.primary_strategy) {
            return context;
        }

        // Try fallback strategies
        for strategy in &self.config.fallback_strategies {
            if let Some(context) = self.try_strategy(request, *strategy) {
                return context;
            }
        }

        Err(RoutingError::NoTenantIdentifier)
    }

    /// Try a specific routing strategy
    fn try_strategy(
        &self,
        request: &RequestInfo,
        strategy: RoutingStrategy,
    ) -> Option<RoutingResult<TenantContext>> {
        match strategy {
            RoutingStrategy::Subdomain => {
                let subdomain = request.extract_subdomain()?;
                Some(self.resolve_tenant_by_slug(&subdomain))
            }
            RoutingStrategy::Header => {
                let header_name = self.config.header_name.as_ref()?;
                let tenant_id = request.get_header(header_name)?;
                Some(self.resolve_tenant_by_id(&tenant_id))
            }
            RoutingStrategy::Path => {
                let path_prefix = self.config.path_prefix.as_ref()?;
                let tenant_slug = self.extract_tenant_from_path(request, path_prefix)?;
                Some(self.resolve_tenant_by_slug(&tenant_slug))
            }
            RoutingStrategy::Query => {
                let query_param = self.config.query_param.as_ref()?;
                let tenant_id = request.get_query_param(query_param)?;
                Some(self.resolve_tenant_by_id(&tenant_id))
            }
            RoutingStrategy::ApiKey => {
                let api_key_header = self.config.api_key_header.as_ref()?;
                let api_key = request.get_header(api_key_header)?;
                Some(self.resolve_tenant_by_api_key(&api_key))
            }
        }
    }

    /// Resolve tenant by slug
    fn resolve_tenant_by_slug(&self, slug: &str) -> RoutingResult<TenantContext> {
        let tenant = self.storage.get_tenant_by_slug(slug)?;
        let context = TenantContext::new(tenant.id, tenant.config);
        Ok(context)
    }

    /// Resolve tenant by ID
    fn resolve_tenant_by_id(&self, tenant_id_str: &str) -> RoutingResult<TenantContext> {
        let tenant_id = uuid::Uuid::parse_str(tenant_id_str)
            .map_err(|_| RoutingError::InvalidTenantIdentifier(tenant_id_str.to_string()))?;
        
        let tenant = self.storage.get_tenant(tenant_id)?;
        let context = TenantContext::new(tenant.id, tenant.config);
        Ok(context)
    }

    /// Resolve tenant by API key (placeholder - needs API key storage)
    fn resolve_tenant_by_api_key(&self, _api_key: &str) -> RoutingResult<TenantContext> {
        // TODO: Implement API key to tenant resolution
        // This would require storing API keys and associating them with tenants
        Err(RoutingError::ConfigError("API key routing not implemented".to_string()))
    }

    /// Extract tenant slug from path
    fn extract_tenant_from_path(&self, request: &RequestInfo, prefix: &str) -> Option<String> {
        if !request.path.starts_with(prefix) {
            return None;
        }

        let path_without_prefix = request.path.strip_prefix(prefix)?;
        let parts: Vec<&str> = path_without_prefix.split('/').collect();
        
        if parts.len() >= 2 && !parts[1].is_empty() {
            Some(parts[1].to_string())
        } else {
            None
        }
    }

    /// Update routing configuration
    pub fn update_config(&mut self, config: RoutingConfig) {
        self.config = config;
    }

    /// Get current routing configuration
    pub fn get_config(&self) -> &RoutingConfig {
        &self.config
    }
}

/// Builder for creating request info
pub struct RequestInfoBuilder {
    host: Option<String>,
    headers: Vec<(String, String)>,
    path: Option<String>,
    query_params: Vec<(String, String)>,
    method: Option<String>,
}

impl RequestInfoBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        RequestInfoBuilder {
            host: None,
            headers: Vec::new(),
            path: None,
            query_params: Vec::new(),
            method: None,
        }
    }

    /// Set the host
    pub fn with_host(mut self, host: String) -> Self {
        self.host = Some(host);
        self
    }

    /// Add a header
    pub fn with_header(mut self, name: String, value: String) -> Self {
        self.headers.push((name, value));
        self
    }

    /// Set the path
    pub fn with_path(mut self, path: String) -> Self {
        self.path = Some(path);
        self
    }

    /// Add a query parameter
    pub fn with_query_param(mut self, name: String, value: String) -> Self {
        self.query_params.push((name, value));
        self
    }

    /// Set the method
    pub fn with_method(mut self, method: String) -> Self {
        self.method = Some(method);
        self
    }

    /// Build the request info
    pub fn build(self) -> Result<RequestInfo, String> {
        Ok(RequestInfo {
            host: self.host.ok_or("Host is required")?,
            headers: self.headers,
            path: self.path.ok_or("Path is required")?,
            query_params: self.query_params,
            method: self.method.unwrap_or_else(|| "GET".to_string()),
        })
    }
}

impl Default for RequestInfoBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::types::{Tenant, TenantStatus};
    use std::time::SystemTime;

    fn create_test_tenant(slug: &str) -> Tenant {
        Tenant {
            id: Uuid::new_v4(),
            name: format!("Test Tenant {}", slug),
            slug: slug.to_string(),
            status: TenantStatus::Active,
            config: TenantConfig::default(),
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            deleted_at: None,
            max_users: 100,
            storage_quota_bytes: 1_000_000_000,
            storage_used_bytes: 0,
            contact_email: format!("admin@{}.com", slug),
            metadata: std::collections::HashMap::new(),
        }
    }

    #[test]
    fn test_request_info_get_header() {
        let request = RequestInfo::new(
            "example.com".to_string(),
            vec![("X-Tenant-ID".to_string(), "tenant-123".to_string())],
            "/api/test".to_string(),
            vec![],
            "GET".to_string(),
        );
        
        assert_eq!(request.get_header("X-Tenant-ID"), Some("tenant-123".to_string()));
        assert_eq!(request.get_header("x-tenant-id"), Some("tenant-123".to_string())); // Case-insensitive
    }

    #[test]
    fn test_request_info_extract_subdomain() {
        let request = RequestInfo::new(
            "tenant.example.com".to_string(),
            vec![],
            "/api/test".to_string(),
            vec![],
            "GET".to_string(),
        );
        
        assert_eq!(request.extract_subdomain(), Some("tenant".to_string()));
    }

    #[test]
    fn test_request_info_builder() {
        let request = RequestInfoBuilder::new()
            .with_host("example.com".to_string())
            .with_path("/api/test".to_string())
            .with_method("POST".to_string())
            .build()
            .unwrap();
        
        assert_eq!(request.host, "example.com");
        assert_eq!(request.path, "/api/test");
        assert_eq!(request.method, "POST");
    }

    #[test]
    fn test_extract_tenant_from_path() {
        let router = TenantRouter::with_defaults(
            TenantStorage::new(),
            ContextManager::with_default_storage(),
        );
        
        let request = RequestInfo::new(
            "example.com".to_string(),
            vec![],
            "/tenant/my-tenant/api/test".to_string(),
            vec![],
            "GET".to_string(),
        );
        
        let slug = router.extract_tenant_from_path(&request, "/tenant");
        assert_eq!(slug, Some("my-tenant".to_string()));
    }

    #[test]
    fn test_routing_config_default() {
        let config = RoutingConfig::default();
        assert_eq!(config.primary_strategy, RoutingStrategy::Header);
        assert_eq!(config.header_name, Some("X-Tenant-ID".to_string()));
    }
}
