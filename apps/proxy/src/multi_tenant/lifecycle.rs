use crate::multi_tenant::config::{ConfigError, TenantConfigManager};
use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{
    Role, RoleDefinition, Tenant, TenantConfig, TenantId, TenantStatus, User, UserId,
};
use std::time::SystemTime;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during lifecycle operations
#[derive(Debug, Error)]
pub enum LifecycleError {
    #[error("Tenant not found: {0}")]
    TenantNotFound(TenantId),
    
    #[error("User not found: {0}")]
    UserNotFound(UserId),
    
    #[error("Invalid tenant state transition: {0} -> {1}")]
    InvalidStateTransition(TenantStatus, TenantStatus),
    
    #[error("Tenant has active users: {0}")]
    TenantHasActiveUsers(usize),
    
    #[error("Tenant has data: {0} bytes")]
    TenantHasData(u64),
    
    #[error("Configuration error: {0}")]
    ConfigError(#[from] ConfigError),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Validation error: {0}")]
    ValidationError(String),
}

/// Result type for lifecycle operations
pub type LifecycleResult<T> = Result<T, LifecycleError>;

/// Valid state transitions for tenants
fn is_valid_state_transition(from: TenantStatus, to: TenantStatus) -> bool {
    match (from, to) {
        // Can transition from Active to Suspended or PendingDeletion
        (TenantStatus::Active, TenantStatus::Suspended) => true,
        (TenantStatus::Active, TenantStatus::PendingDeletion) => true,
        
        // Can transition from Suspended to Active or PendingDeletion
        (TenantStatus::Suspended, TenantStatus::Active) => true,
        (TenantStatus::Suspended, TenantStatus::PendingDeletion) => true,
        
        // Can transition from PendingDeletion to Deleted
        (TenantStatus::PendingDeletion, TenantStatus::Deleted) => true,
        
        // Same state is always valid (no-op)
        (from, to) if from == to => true,
        
        // All other transitions are invalid
        _ => false,
    }
}

/// Tenant lifecycle manager
pub struct TenantLifecycleManager {
    storage: TenantStorage,
    config_manager: TenantConfigManager,
}

impl TenantLifecycleManager {
    /// Create a new tenant lifecycle manager
    pub fn new(
        storage: TenantStorage,
        config_manager: TenantConfigManager,
    ) -> Self {
        TenantLifecycleManager {
            storage,
            config_manager,
        }
    }

    /// Create a new tenant
    pub fn create_tenant(
        &self,
        name: String,
        slug: String,
        contact_email: String,
        config: Option<TenantConfig>,
    ) -> LifecycleResult<Tenant> {
        // Validate slug
        self.validate_slug(&slug)?;

        // Validate email
        self.validate_email(&contact_email)?;

        // Create tenant with default config if not provided
        let tenant_config = config.unwrap_or_else(|| self.config_manager.create_default_config());
        
        let tenant = Tenant {
            id: Uuid::new_v4(),
            name: name.clone(),
            slug: slug.clone(),
            status: TenantStatus::Active,
            config: tenant_config,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            deleted_at: None,
            max_users: 100,
            storage_quota_bytes: 1_000_000_000,
            storage_used_bytes: 0,
            contact_email,
            metadata: std::collections::HashMap::new(),
        };

        let created = self.storage.create_tenant(tenant.clone())?;
        
        tracing::info!("Created tenant: {} ({})", created.name, created.id);
        Ok(created)
    }

    /// Suspend a tenant
    pub fn suspend_tenant(&self, tenant_id: TenantId) -> LifecycleResult<Tenant> {
        let mut tenant = self.storage.get_tenant(tenant_id)?;
        
        if !is_valid_state_transition(tenant.status, TenantStatus::Suspended) {
            return Err(LifecycleError::InvalidStateTransition(
                tenant.status,
                TenantStatus::Suspended,
            ));
        }

        tenant.status = TenantStatus::Suspended;
        tenant.updated_at = SystemTime::now();
        
        let updated = self.storage.update_tenant(tenant.clone())?;
        
        tracing::info!("Suspended tenant: {}", tenant_id);
        Ok(updated)
    }

    /// Activate a suspended tenant
    pub fn activate_tenant(&self, tenant_id: TenantId) -> LifecycleResult<Tenant> {
        let mut tenant = self.storage.get_tenant(tenant_id)?;
        
        if !is_valid_state_transition(tenant.status, TenantStatus::Active) {
            return Err(LifecycleError::InvalidStateTransition(
                tenant.status,
                TenantStatus::Active,
            ));
        }

        tenant.status = TenantStatus::Active;
        tenant.updated_at = SystemTime::now();
        
        let updated = self.storage.update_tenant(tenant.clone())?;
        
        tracing::info!("Activated tenant: {}", tenant_id);
        Ok(updated)
    }

    /// Mark a tenant for deletion
    pub fn mark_for_deletion(&self, tenant_id: TenantId) -> LifecycleResult<Tenant> {
        let mut tenant = self.storage.get_tenant(tenant_id)?;
        
        if !is_valid_state_transition(tenant.status, TenantStatus::PendingDeletion) {
            return Err(LifecycleError::InvalidStateTransition(
                tenant.status,
                TenantStatus::PendingDeletion,
            ));
        }

        // Check if tenant has active users
        let users = self.storage.list_tenant_users(tenant_id)?;
        let active_users: Vec<_> = users.into_iter().filter(|u| u.active).collect();
        
        if !active_users.is_empty() {
            return Err(LifecycleError::TenantHasActiveUsers(active_users.len()));
        }

        tenant.status = TenantStatus::PendingDeletion;
        tenant.updated_at = SystemTime::now();
        
        let updated = self.storage.update_tenant(tenant.clone())?;
        
        tracing::info!("Marked tenant for deletion: {}", tenant_id);
        Ok(updated)
    }

    /// Delete a tenant (permanently)
    pub fn delete_tenant(&self, tenant_id: TenantId) -> LifecycleResult<()> {
        let tenant = self.storage.get_tenant(tenant_id)?;
        
        if tenant.status != TenantStatus::PendingDeletion {
            return Err(LifecycleError::InvalidStateTransition(
                tenant.status,
                TenantStatus::Deleted,
            ));
        }

        // Check if tenant has data
        if tenant.storage_used_bytes > 0 {
            return Err(LifecycleError::TenantHasData(tenant.storage_used_bytes));
        }

        // Delete all users
        let users = self.storage.list_tenant_users(tenant_id)?;
        for user in users {
            self.storage.delete_user(user.id)?;
        }

        // Delete all roles
        let roles = self.storage.list_tenant_roles(tenant_id)?;
        for role in roles {
            self.storage.delete_role(role.id)?;
        }

        // Delete the tenant
        self.storage.delete_tenant(tenant_id)?;
        
        // Clear configuration cache
        self.config_manager.clear_cache(tenant_id)?;
        
        tracing::info!("Deleted tenant: {}", tenant_id);
        Ok(())
    }

    /// Create a user for a tenant
    pub fn create_user(
        &self,
        tenant_id: TenantId,
        name: String,
        email: String,
        role: Role,
    ) -> LifecycleResult<User> {
        // Validate tenant exists and is active
        let tenant = self.storage.get_tenant(tenant_id)?;
        if tenant.status != TenantStatus::Active {
            return Err(LifecycleError::ValidationError(
                "Cannot create user for inactive tenant".to_string()
            ));
        }

        // Check user limit
        let current_users = self.storage.list_tenant_users(tenant_id)?;
        if current_users.len() >= tenant.max_users {
            return Err(LifecycleError::ValidationError(
                "Tenant has reached maximum user limit".to_string()
            ));
        }

        // Validate email
        self.validate_email(&email)?;

        let user = User {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            email,
            role,
            active: true,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            last_login_at: None,
            metadata: std::collections::HashMap::new(),
        };

        let created = self.storage.create_user(user.clone())?;
        
        tracing::info!("Created user: {} for tenant: {}", created.email, tenant_id);
        Ok(created)
    }

    /// Deactivate a user
    pub fn deactivate_user(&self, user_id: UserId) -> LifecycleResult<User> {
        let mut user = self.storage.get_user(user_id)?;
        user.active = false;
        user.updated_at = SystemTime::now();
        
        let updated = self.storage.update_user(user.clone())?;
        
        tracing::info!("Deactivated user: {}", user_id);
        Ok(updated)
    }

    /// Activate a user
    pub fn activate_user(&self, user_id: UserId) -> LifecycleResult<User> {
        let mut user = self.storage.get_user(user_id)?;
        user.active = true;
        user.updated_at = SystemTime::now();
        
        let updated = self.storage.update_user(user.clone())?;
        
        tracing::info!("Activated user: {}", user_id);
        Ok(updated)
    }

    /// Delete a user
    pub fn delete_user(&self, user_id: UserId) -> LifecycleResult<()> {
        self.storage.delete_user(user_id)?;
        
        tracing::info!("Deleted user: {}", user_id);
        Ok(())
    }

    /// Create a custom role for a tenant
    pub fn create_role(
        &self,
        tenant_id: TenantId,
        name: String,
        description: String,
        permissions: Vec<crate::multi_tenant::types::Permission>,
    ) -> LifecycleResult<RoleDefinition> {
        // Validate tenant exists
        self.storage.get_tenant(tenant_id)?;

        let role = RoleDefinition {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            description,
            permissions,
            created_at: SystemTime::now(),
        };

        let created = self.storage.create_role(role.clone())?;
        
        tracing::info!("Created role: {} for tenant: {}", created.name, tenant_id);
        Ok(created)
    }

    /// Update tenant storage usage
    pub fn update_storage_usage(
        &self,
        tenant_id: TenantId,
        bytes_used: u64,
    ) -> LifecycleResult<()> {
        let mut tenant = self.storage.get_tenant(tenant_id)?;
        
        if bytes_used > tenant.storage_quota_bytes {
            return Err(LifecycleError::ValidationError(
                format!(
                    "Storage usage {} exceeds quota {}",
                    bytes_used, tenant.storage_quota_bytes
                )
            ));
        }

        tenant.storage_used_bytes = bytes_used;
        tenant.updated_at = SystemTime::now();
        
        self.storage.update_tenant(tenant)?;
        
        Ok(())
    }

    /// Get tenant status
    pub fn get_tenant_status(&self, tenant_id: TenantId) -> LifecycleResult<TenantStatus> {
        let tenant = self.storage.get_tenant(tenant_id)?;
        Ok(tenant.status)
    }

    /// Validate tenant slug
    fn validate_slug(&self, slug: &str) -> LifecycleResult<()> {
        if slug.is_empty() {
            return Err(LifecycleError::ValidationError(
                "Tenant slug cannot be empty".to_string()
            ));
        }

        if slug.len() > 100 {
            return Err(LifecycleError::ValidationError(
                "Tenant slug too long (max 100 characters)".to_string()
            ));
        }

        if !slug.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(LifecycleError::ValidationError(
                "Tenant slug can only contain alphanumeric characters, hyphens, and underscores".to_string()
            ));
        }

        Ok(())
    }

    /// Validate email address
    fn validate_email(&self, email: &str) -> LifecycleResult<()> {
        if email.is_empty() {
            return Err(LifecycleError::ValidationError(
                "Email cannot be empty".to_string()
            ));
        }

        if !email.contains('@') {
            return Err(LifecycleError::ValidationError(
                "Invalid email format".to_string()
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::config::GlobalConfigDefaults;

    #[test]
    fn test_valid_state_transitions() {
        assert!(is_valid_state_transition(TenantStatus::Active, TenantStatus::Suspended));
        assert!(is_valid_state_transition(TenantStatus::Active, TenantStatus::PendingDeletion));
        assert!(is_valid_state_transition(TenantStatus::Suspended, TenantStatus::Active));
        assert!(is_valid_state_transition(TenantStatus::PendingDeletion, TenantStatus::Deleted));
        assert!(!is_valid_state_transition(TenantStatus::Deleted, TenantStatus::Active));
        assert!(!is_valid_state_transition(TenantStatus::Active, TenantStatus::Deleted));
    }

    #[test]
    fn test_create_tenant() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        let tenant = lifecycle
            .create_tenant(
                "Test Tenant".to_string(),
                "test-tenant".to_string(),
                "admin@example.com".to_string(),
                None,
            )
            .unwrap();
        
        assert_eq!(tenant.status, TenantStatus::Active);
        assert_eq!(tenant.slug, "test-tenant");
    }

    #[test]
    fn test_suspend_and_activate_tenant() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        let tenant = lifecycle
            .create_tenant(
                "Test Tenant".to_string(),
                "test-tenant".to_string(),
                "admin@example.com".to_string(),
                None,
            )
            .unwrap();
        
        let suspended = lifecycle.suspend_tenant(tenant.id).unwrap();
        assert_eq!(suspended.status, TenantStatus::Suspended);
        
        let activated = lifecycle.activate_tenant(tenant.id).unwrap();
        assert_eq!(activated.status, TenantStatus::Active);
    }

    #[test]
    fn test_invalid_state_transition() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        let tenant = lifecycle
            .create_tenant(
                "Test Tenant".to_string(),
                "test-tenant".to_string(),
                "admin@example.com".to_string(),
                None,
            )
            .unwrap();
        
        // Try to transition from Deleted to Active (should fail)
        let deleted = lifecycle.mark_for_deletion(tenant.id).unwrap();
        assert_eq!(deleted.status, TenantStatus::PendingDeletion);
        
        // Try to transition from PendingDeletion to Active (should fail)
        let result = lifecycle.activate_tenant(tenant.id);
        assert!(result.is_err());
    }

    #[test]
    fn test_create_user() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        let tenant = lifecycle
            .create_tenant(
                "Test Tenant".to_string(),
                "test-tenant".to_string(),
                "admin@example.com".to_string(),
                None,
            )
            .unwrap();
        
        let user = lifecycle
            .create_user(
                tenant.id,
                "Test User".to_string(),
                "user@example.com".to_string(),
                Role::User,
            )
            .unwrap();
        
        assert_eq!(user.tenant_id, tenant.id);
        assert!(user.active);
    }

    #[test]
    fn test_validate_slug() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        assert!(lifecycle.validate_slug("valid-slug").is_ok());
        assert!(lifecycle.validate_slug("valid_slug").is_ok());
        assert!(lifecycle.validate_slug("validslug123").is_ok());
        assert!(lifecycle.validate_slug("").is_err());
        assert!(lifecycle.validate_slug("invalid slug").is_err());
    }

    #[test]
    fn test_validate_email() {
        let storage = TenantStorage::new();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle = TenantLifecycleManager::new(storage, config_manager);
        
        assert!(lifecycle.validate_email("user@example.com").is_ok());
        assert!(lifecycle.validate_email("").is_err());
        assert!(lifecycle.validate_email("invalid-email").is_err());
    }
}
