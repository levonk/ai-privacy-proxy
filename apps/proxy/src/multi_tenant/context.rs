use crate::multi_tenant::types::{Permission, Role, TenantContext, TenantId, UserId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur when working with tenant context
#[derive(Debug, Error)]
pub enum ContextError {
    #[error("Tenant not found: {0}")]
    TenantNotFound(TenantId),
    
    #[error("User not found: {0}")]
    UserNotFound(UserId),
    
    #[error("Access denied for user {0} in tenant {1}")]
    AccessDenied(UserId, TenantId),
    
    #[error("Invalid tenant context: {0}")]
    InvalidContext(String),
    
    #[error("Context storage error: {0}")]
    StorageError(String),
}

/// Result type for context operations
pub type ContextResult<T> = Result<T, ContextError>;

/// Thread-safe tenant context storage
#[derive(Clone)]
pub struct ContextStorage {
    /// In-memory storage of tenant contexts
    contexts: Arc<RwLock<HashMap<TenantId, TenantContext>>>,
}

impl ContextStorage {
    /// Create a new context storage
    pub fn new() -> Self {
        ContextStorage {
            contexts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Store a tenant context
    pub fn store_context(&self, context: TenantContext) -> ContextResult<()> {
        let mut contexts = self.contexts.write()
            .map_err(|e| ContextError::StorageError(e.to_string()))?;
        
        contexts.insert(context.tenant_id, context);
        Ok(())
    }

    /// Retrieve a tenant context
    pub fn get_context(&self, tenant_id: TenantId) -> ContextResult<TenantContext> {
        let contexts = self.contexts.read()
            .map_err(|e| ContextError::StorageError(e.to_string()))?;
        
        contexts.get(&tenant_id)
            .cloned()
            .ok_or(ContextError::TenantNotFound(tenant_id))
    }

    /// Remove a tenant context
    pub fn remove_context(&self, tenant_id: TenantId) -> ContextResult<()> {
        let mut contexts = self.contexts.write()
            .map_err(|e| ContextError::StorageError(e.to_string()))?;
        
        contexts.remove(&tenant_id)
            .ok_or(ContextError::TenantNotFound(tenant_id))?;
        
        Ok(())
    }

    /// Check if a context exists
    pub fn has_context(&self, tenant_id: TenantId) -> bool {
        let contexts = self.contexts.read()
            .map_err(|e| ContextError::StorageError(e.to_string()))
            .unwrap();
        
        contexts.contains_key(&tenant_id)
    }

    /// Get all tenant IDs
    pub fn all_tenant_ids(&self) -> Vec<TenantId> {
        let contexts = self.contexts.read()
            .map_err(|e| ContextError::StorageError(e.to_string()))
            .unwrap();
        
        contexts.keys().cloned().collect()
    }
}

impl Default for ContextStorage {
    fn default() -> Self {
        Self::new()
    }
}

/// Tenant context manager for request processing
pub struct ContextManager {
    storage: ContextStorage,
}

impl ContextManager {
    /// Create a new context manager
    pub fn new(storage: ContextStorage) -> Self {
        ContextManager { storage }
    }

    /// Create a context manager with default storage
    pub fn with_default_storage() -> Self {
        ContextManager {
            storage: ContextStorage::new(),
        }
    }

    /// Set the tenant context for the current request
    pub fn set_context(&self, context: TenantContext) -> ContextResult<()> {
        self.storage.store_context(context)
    }

    /// Get the tenant context for the current request
    pub fn get_context(&self, tenant_id: TenantId) -> ContextResult<TenantContext> {
        self.storage.get_context(tenant_id)
    }

    /// Check if a user has a specific permission
    pub fn check_permission(
        &self,
        tenant_id: TenantId,
        permission: Permission,
    ) -> ContextResult<bool> {
        let context = self.get_context(tenant_id)?;
        Ok(context.has_permission(permission))
    }

    /// Require a specific permission (returns error if not granted)
    pub fn require_permission(
        &self,
        tenant_id: TenantId,
        permission: Permission,
    ) -> ContextResult<()> {
        let context = self.get_context(tenant_id)?;
        
        if context.has_permission(permission) {
            Ok(())
        } else {
            let user_id = context.user_id.unwrap_or_else(|| UserId::new_v4());
            Err(ContextError::AccessDenied(user_id, tenant_id))
        }
    }

    /// Add metadata to the current context
    pub fn add_metadata(
        &self,
        tenant_id: TenantId,
        key: String,
        value: String,
    ) -> ContextResult<()> {
        let mut contexts = self.storage.contexts.write()
            .map_err(|e| ContextError::StorageError(e.to_string()))?;
        
        let context = contexts.get_mut(&tenant_id)
            .ok_or(ContextError::TenantNotFound(tenant_id))?;
        
        context.metadata.insert(key, value);
        Ok(())
    }

    /// Get metadata from the current context
    pub fn get_metadata(
        &self,
        tenant_id: TenantId,
        key: &str,
    ) -> ContextResult<Option<String>> {
        let context = self.get_context(tenant_id)?;
        Ok(context.metadata.get(key).cloned())
    }

    /// Clear all contexts (useful for testing)
    pub fn clear_all(&self) -> ContextResult<()> {
        let mut contexts = self.storage.contexts.write()
            .map_err(|e| ContextError::StorageError(e.to_string()))?;
        
        contexts.clear();
        Ok(())
    }
}

impl Default for ContextManager {
    fn default() -> Self {
        Self::with_default_storage()
    }
}

/// Request-scoped tenant context
pub struct RequestContext {
    /// The tenant context
    context: TenantContext,
    /// Request ID for tracing
    request_id: String,
}

impl RequestContext {
    /// Create a new request context
    pub fn new(context: TenantContext, request_id: String) -> Self {
        RequestContext {
            context,
            request_id,
        }
    }

    /// Get the tenant context
    pub fn context(&self) -> &TenantContext {
        &self.context
    }

    /// Get the tenant ID
    pub fn tenant_id(&self) -> TenantId {
        self.context.tenant_id
    }

    /// Get the user ID (if authenticated)
    pub fn user_id(&self) -> Option<UserId> {
        self.context.user_id
    }

    /// Get the user role (if authenticated)
    pub fn user_role(&self) -> Option<Role> {
        self.context.user_role
    }

    /// Get the request ID
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// Check if the user has a specific permission
    pub fn has_permission(&self, permission: Permission) -> bool {
        self.context.has_permission(permission)
    }

    /// Require a specific permission
    pub fn require_permission(&self, permission: Permission) -> ContextResult<()> {
        if self.has_permission(permission) {
            Ok(())
        } else {
            let user_id = self.context.user_id.unwrap_or_else(|| UserId::new_v4());
            Err(ContextError::AccessDenied(user_id, self.context.tenant_id))
        }
    }

    /// Add request-specific metadata
    pub fn add_metadata(&mut self, key: String, value: String) {
        self.context.metadata.insert(key, value);
    }

    /// Get metadata
    pub fn get_metadata(&self, key: &str) -> Option<String> {
        self.context.metadata.get(key).cloned()
    }
}

/// Builder for creating tenant contexts
pub struct TenantContextBuilder {
    tenant_id: TenantId,
    user_id: Option<UserId>,
    user_role: Option<Role>,
    config: crate::multi_tenant::types::TenantConfig,
    metadata: HashMap<String, String>,
}

impl TenantContextBuilder {
    /// Create a new builder
    pub fn new(tenant_id: TenantId, config: crate::multi_tenant::types::TenantConfig) -> Self {
        TenantContextBuilder {
            tenant_id,
            user_id: None,
            user_role: None,
            config,
            metadata: HashMap::new(),
        }
    }

    /// Set the user ID
    pub fn with_user_id(mut self, user_id: UserId) -> Self {
        self.user_id = Some(user_id);
        self
    }

    /// Set the user role
    pub fn with_user_role(mut self, role: Role) -> Self {
        self.user_role = Some(role);
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Build the tenant context
    pub fn build(self) -> TenantContext {
        TenantContext {
            tenant_id: self.tenant_id,
            user_id: self.user_id,
            user_role: self.user_role,
            config: self.config,
            metadata: self.metadata,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::types::TenantConfig;

    #[test]
    fn test_context_storage_store_and_retrieve() {
        let storage = ContextStorage::new();
        let tenant_id = Uuid::new_v4();
        let context = TenantContext::new(tenant_id, TenantConfig::default());
        
        storage.store_context(context.clone()).unwrap();
        let retrieved = storage.get_context(tenant_id).unwrap();
        
        assert_eq!(retrieved.tenant_id, tenant_id);
    }

    #[test]
    fn test_context_storage_remove() {
        let storage = ContextStorage::new();
        let tenant_id = Uuid::new_v4();
        let context = TenantContext::new(tenant_id, TenantConfig::default());
        
        storage.store_context(context).unwrap();
        storage.remove_context(tenant_id).unwrap();
        
        assert!(storage.get_context(tenant_id).is_err());
    }

    #[test]
    fn test_context_manager_check_permission() {
        let manager = ContextManager::with_default_storage();
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let context = TenantContext::with_user(tenant_id, user_id, Role::Admin, TenantConfig::default());
        
        manager.set_context(context).unwrap();
        assert!(manager.check_permission(tenant_id, Permission::Administer).unwrap());
    }

    #[test]
    fn test_context_manager_require_permission_success() {
        let manager = ContextManager::with_default_storage();
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let context = TenantContext::with_user(tenant_id, user_id, Role::Admin, TenantConfig::default());
        
        manager.set_context(context).unwrap();
        assert!(manager.require_permission(tenant_id, Permission::Administer).is_ok());
    }

    #[test]
    fn test_context_manager_require_permission_failure() {
        let manager = ContextManager::with_default_storage();
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let context = TenantContext::with_user(tenant_id, user_id, Role::ReadOnly, TenantConfig::default());
        
        manager.set_context(context).unwrap();
        assert!(manager.require_permission(tenant_id, Permission::Administer).is_err());
    }

    #[test]
    fn test_request_context() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let context = TenantContext::with_user(tenant_id, user_id, Role::Admin, TenantConfig::default());
        let request_id = "test-request-123".to_string();
        
        let request_context = RequestContext::new(context, request_id);
        
        assert_eq!(request_context.tenant_id(), tenant_id);
        assert_eq!(request_context.user_id(), Some(user_id));
        assert_eq!(request_context.request_id(), "test-request-123");
    }

    #[test]
    fn test_tenant_context_builder() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        
        let context = TenantContextBuilder::new(tenant_id, TenantConfig::default())
            .with_user_id(user_id)
            .with_user_role(Role::User)
            .with_metadata("key".to_string(), "value".to_string())
            .build();
        
        assert_eq!(context.tenant_id, tenant_id);
        assert_eq!(context.user_id, Some(user_id));
        assert_eq!(context.user_role, Some(Role::User));
        assert_eq!(context.metadata.get("key"), Some(&"value".to_string()));
    }
}
