use crate::multi_tenant::types::{
    Role, RoleDefinition, RoleId, Tenant, TenantConfig, TenantId, TenantStatus, User, UserId,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during storage operations
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Tenant not found: {0}")]
    TenantNotFound(TenantId),
    
    #[error("User not found: {0}")]
    UserNotFound(UserId),
    
    #[error("Role not found: {0}")]
    RoleNotFound(RoleId),
    
    #[error("Duplicate tenant: {0}")]
    DuplicateTenant(String),
    
    #[error("Duplicate user: {0}")]
    DuplicateUser(String),
    
    #[error("Storage error: {0}")]
    StorageError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
}

/// Result type for storage operations
pub type StorageResult<T> = Result<T, StorageError>;

/// In-memory tenant storage (can be replaced with database implementation)
#[derive(Clone)]
pub struct TenantStorage {
    /// Tenants indexed by ID
    tenants: Arc<RwLock<HashMap<TenantId, Tenant>>>,
    
    /// Users indexed by ID
    users: Arc<RwLock<HashMap<UserId, User>>>,
    
    /// Roles indexed by ID
    roles: Arc<RwLock<HashMap<RoleId, RoleDefinition>>>,
    
    /// Users indexed by tenant ID
    tenant_users: Arc<RwLock<HashMap<TenantId, Vec<UserId>>>>,
    
    /// Roles indexed by tenant ID
    tenant_roles: Arc<RwLock<HashMap<TenantId, Vec<RoleId>>>>,
    
    /// Tenant slug to ID mapping
    slug_to_id: Arc<RwLock<HashMap<String, TenantId>>>,
    
    /// User email to ID mapping
    email_to_id: Arc<RwLock<HashMap<String, UserId>>>,
}

impl TenantStorage {
    /// Create a new tenant storage
    pub fn new() -> Self {
        TenantStorage {
            tenants: Arc::new(RwLock::new(HashMap::new())),
            users: Arc::new(RwLock::new(HashMap::new())),
            roles: Arc::new(RwLock::new(HashMap::new())),
            tenant_users: Arc::new(RwLock::new(HashMap::new())),
            tenant_roles: Arc::new(RwLock::new(HashMap::new())),
            slug_to_id: Arc::new(RwLock::new(HashMap::new())),
            email_to_id: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new tenant
    pub fn create_tenant(&self, tenant: Tenant) -> StorageResult<Tenant> {
        // Check for duplicate slug
        let mut slug_map = self.slug_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        if slug_map.contains_key(&tenant.slug) {
            return Err(StorageError::DuplicateTenant(tenant.slug));
        }
        
        // Store tenant
        let mut tenants = self.tenants.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let tenant_id = tenant.id;
        let slug = tenant.slug.clone();
        
        tenants.insert(tenant_id, tenant.clone());
        slug_map.insert(slug, tenant_id);
        
        // Initialize empty user and role lists
        let mut tenant_users = self.tenant_users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut tenant_roles = self.tenant_roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenant_users.insert(tenant_id, Vec::new());
        tenant_roles.insert(tenant_id, Vec::new());
        
        Ok(tenant)
    }

    /// Get a tenant by ID
    pub fn get_tenant(&self, tenant_id: TenantId) -> StorageResult<Tenant> {
        let tenants = self.tenants.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenants.get(&tenant_id)
            .cloned()
            .ok_or(StorageError::TenantNotFound(tenant_id))
    }

    /// Get a tenant by slug
    pub fn get_tenant_by_slug(&self, slug: &str) -> StorageResult<Tenant> {
        let slug_map = self.slug_to_id.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let tenant_id = slug_map.get(slug)
            .ok_or_else(|| StorageError::TenantNotFound(Uuid::new_v4()))?;
        
        self.get_tenant(*tenant_id)
    }

    /// Update a tenant
    pub fn update_tenant(&self, tenant: Tenant) -> StorageResult<Tenant> {
        let mut tenants = self.tenants.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let tenant_id = tenant.id;
        
        if !tenants.contains_key(&tenant_id) {
            return Err(StorageError::TenantNotFound(tenant_id));
        }
        
        tenants.insert(tenant_id, tenant.clone());
        Ok(tenant)
    }

    /// Delete a tenant
    pub fn delete_tenant(&self, tenant_id: TenantId) -> StorageResult<()> {
        let mut tenants = self.tenants.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let tenant = tenants.remove(&tenant_id)
            .ok_or(StorageError::TenantNotFound(tenant_id))?;
        
        // Remove from slug mapping
        let mut slug_map = self.slug_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        slug_map.remove(&tenant.slug);
        
        // Remove tenant users and roles
        let mut tenant_users = self.tenant_users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut tenant_roles = self.tenant_roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenant_users.remove(&tenant_id);
        tenant_roles.remove(&tenant_id);
        
        Ok(())
    }

    /// List all tenants
    pub fn list_tenants(&self) -> StorageResult<Vec<Tenant>> {
        let tenants = self.tenants.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        Ok(tenants.values().cloned().collect())
    }

    /// Create a new user
    pub fn create_user(&self, user: User) -> StorageResult<User> {
        // Check for duplicate email
        let mut email_map = self.email_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        if email_map.contains_key(&user.email) {
            return Err(StorageError::DuplicateUser(user.email));
        }
        
        // Store user
        let mut users = self.users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let user_id = user.id;
        let email = user.email.clone();
        let tenant_id = user.tenant_id;
        
        users.insert(user_id, user.clone());
        email_map.insert(email, user_id);
        
        // Add to tenant's user list
        let mut tenant_users = self.tenant_users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenant_users.entry(tenant_id).or_insert_with(Vec::new).push(user_id);
        
        Ok(user)
    }

    /// Get a user by ID
    pub fn get_user(&self, user_id: UserId) -> StorageResult<User> {
        let users = self.users.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        users.get(&user_id)
            .cloned()
            .ok_or(StorageError::UserNotFound(user_id))
    }

    /// Get a user by email
    pub fn get_user_by_email(&self, email: &str) -> StorageResult<User> {
        let email_map = self.email_to_id.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let user_id = email_map.get(email)
            .ok_or_else(|| StorageError::UserNotFound(Uuid::new_v4()))?;
        
        self.get_user(*user_id)
    }

    /// Update a user
    pub fn update_user(&self, user: User) -> StorageResult<User> {
        let mut users = self.users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let user_id = user.id;
        
        if !users.contains_key(&user_id) {
            return Err(StorageError::UserNotFound(user_id));
        }
        
        users.insert(user_id, user.clone());
        Ok(user)
    }

    /// Delete a user
    pub fn delete_user(&self, user_id: UserId) -> StorageResult<()> {
        let mut users = self.users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let user = users.remove(&user_id)
            .ok_or(StorageError::UserNotFound(user_id))?;
        
        // Remove from email mapping
        let mut email_map = self.email_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        email_map.remove(&user.email);
        
        // Remove from tenant's user list
        let mut tenant_users = self.tenant_users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        if let Some(user_list) = tenant_users.get_mut(&user.tenant_id) {
            user_list.retain(|id| *id != user_id);
        }
        
        Ok(())
    }

    /// List users for a tenant
    pub fn list_tenant_users(&self, tenant_id: TenantId) -> StorageResult<Vec<User>> {
        let tenant_users = self.tenant_users.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let user_ids = tenant_users.get(&tenant_id)
            .ok_or_else(|| StorageError::TenantNotFound(tenant_id))?;
        
        let users = self.users.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let mut result = Vec::new();
        for user_id in user_ids {
            if let Some(user) = users.get(user_id) {
                result.push(user.clone());
            }
        }
        
        Ok(result)
    }

    /// Create a new role
    pub fn create_role(&self, role: RoleDefinition) -> StorageResult<RoleDefinition> {
        let mut roles = self.roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let role_id = role.id;
        let tenant_id = role.tenant_id;
        
        roles.insert(role_id, role.clone());
        
        // Add to tenant's role list
        let mut tenant_roles = self.tenant_roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenant_roles.entry(tenant_id).or_insert_with(Vec::new).push(role_id);
        
        Ok(role)
    }

    /// Get a role by ID
    pub fn get_role(&self, role_id: RoleId) -> StorageResult<RoleDefinition> {
        let roles = self.roles.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        roles.get(&role_id)
            .cloned()
            .ok_or(StorageError::RoleNotFound(role_id))
    }

    /// Update a role
    pub fn update_role(&self, role: RoleDefinition) -> StorageResult<RoleDefinition> {
        let mut roles = self.roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let role_id = role.id;
        
        if !roles.contains_key(&role_id) {
            return Err(StorageError::RoleNotFound(role_id));
        }
        
        roles.insert(role_id, role.clone());
        Ok(role)
    }

    /// Delete a role
    pub fn delete_role(&self, role_id: RoleId) -> StorageResult<()> {
        let mut roles = self.roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let role = roles.remove(&role_id)
            .ok_or(StorageError::RoleNotFound(role_id))?;
        
        // Remove from tenant's role list
        let mut tenant_roles = self.tenant_roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        if let Some(role_list) = tenant_roles.get_mut(&role.tenant_id) {
            role_list.retain(|id| *id != role_id);
        }
        
        Ok(())
    }

    /// List roles for a tenant
    pub fn list_tenant_roles(&self, tenant_id: TenantId) -> StorageResult<Vec<RoleDefinition>> {
        let tenant_roles = self.tenant_roles.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let role_ids = tenant_roles.get(&tenant_id)
            .ok_or_else(|| StorageError::TenantNotFound(tenant_id))?;
        
        let roles = self.roles.read()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let mut result = Vec::new();
        for role_id in role_ids {
            if let Some(role) = roles.get(role_id) {
                result.push(role.clone());
            }
        }
        
        Ok(result)
    }

    /// Update tenant configuration
    pub fn update_tenant_config(
        &self,
        tenant_id: TenantId,
        config: TenantConfig,
    ) -> StorageResult<()> {
        let mut tenants = self.tenants.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        let tenant = tenants.get_mut(&tenant_id)
            .ok_or(StorageError::TenantNotFound(tenant_id))?;
        
        tenant.config = config;
        Ok(())
    }

    /// Get tenant configuration
    pub fn get_tenant_config(&self, tenant_id: TenantId) -> StorageResult<TenantConfig> {
        let tenant = self.get_tenant(tenant_id)?;
        Ok(tenant.config)
    }

    /// Clear all data (useful for testing)
    pub fn clear_all(&self) -> StorageResult<()> {
        let mut tenants = self.tenants.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut users = self.users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut roles = self.roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut tenant_users = self.tenant_users.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut tenant_roles = self.tenant_roles.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut slug_map = self.slug_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        let mut email_map = self.email_to_id.write()
            .map_err(|e| StorageError::StorageError(e.to_string()))?;
        
        tenants.clear();
        users.clear();
        roles.clear();
        tenant_users.clear();
        tenant_roles.clear();
        slug_map.clear();
        email_map.clear();
        
        Ok(())
    }
}

impl Default for TenantStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            metadata: HashMap::new(),
        }
    }

    fn create_test_user(tenant_id: TenantId, email: &str) -> User {
        User {
            id: Uuid::new_v4(),
            tenant_id,
            name: "Test User".to_string(),
            email: email.to_string(),
            role: Role::User,
            active: true,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            last_login_at: None,
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn test_create_and_get_tenant() {
        let storage = TenantStorage::new();
        let tenant = create_test_tenant("test-tenant");
        
        let created = storage.create_tenant(tenant.clone()).unwrap();
        let retrieved = storage.get_tenant(created.id).unwrap();
        
        assert_eq!(retrieved.slug, "test-tenant");
    }

    #[test]
    fn test_create_duplicate_tenant() {
        let storage = TenantStorage::new();
        let tenant = create_test_tenant("test-tenant");
        
        storage.create_tenant(tenant.clone()).unwrap();
        let result = storage.create_tenant(tenant);
        
        assert!(result.is_err());
    }

    #[test]
    fn test_get_tenant_by_slug() {
        let storage = TenantStorage::new();
        let tenant = create_test_tenant("test-tenant");
        
        storage.create_tenant(tenant.clone()).unwrap();
        let retrieved = storage.get_tenant_by_slug("test-tenant").unwrap();
        
        assert_eq!(retrieved.slug, "test-tenant");
    }

    #[test]
    fn test_update_tenant() {
        let storage = TenantStorage::new();
        let mut tenant = create_test_tenant("test-tenant");
        
        let mut created = storage.create_tenant(tenant.clone()).unwrap();
        created.name = "Updated Name".to_string();
        
        let updated = storage.update_tenant(created.clone()).unwrap();
        assert_eq!(updated.name, "Updated Name");
    }

    #[test]
    fn test_delete_tenant() {
        let storage = TenantStorage::new();
        let tenant = create_test_tenant("test-tenant");
        
        let created = storage.create_tenant(tenant.clone()).unwrap();
        storage.delete_tenant(created.id).unwrap();
        
        let result = storage.get_tenant(created.id);
        assert!(result.is_err());
    }

    #[test]
    fn test_create_and_get_user() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test-tenant")).unwrap();
        let user = create_test_user(tenant.id, "user@example.com");
        
        let created = storage.create_user(user.clone()).unwrap();
        let retrieved = storage.get_user(created.id).unwrap();
        
        assert_eq!(retrieved.email, "user@example.com");
    }

    #[test]
    fn test_get_user_by_email() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test-tenant")).unwrap();
        let user = create_test_user(tenant.id, "user@example.com");
        
        storage.create_user(user.clone()).unwrap();
        let retrieved = storage.get_user_by_email("user@example.com").unwrap();
        
        assert_eq!(retrieved.email, "user@example.com");
    }

    #[test]
    fn test_list_tenant_users() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test-tenant")).unwrap();
        
        let user1 = storage.create_user(create_test_user(tenant.id, "user1@example.com")).unwrap();
        let user2 = storage.create_user(create_test_user(tenant.id, "user2@example.com")).unwrap();
        
        let users = storage.list_tenant_users(tenant.id).unwrap();
        assert_eq!(users.len(), 2);
    }

    #[test]
    fn test_create_and_get_role() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test-tenant")).unwrap();
        
        let role = RoleDefinition {
            id: Uuid::new_v4(),
            tenant_id: tenant.id,
            name: "Custom Role".to_string(),
            description: "A custom role".to_string(),
            permissions: vec![],
            created_at: SystemTime::now(),
        };
        
        let created = storage.create_role(role.clone()).unwrap();
        let retrieved = storage.get_role(created.id).unwrap();
        
        assert_eq!(retrieved.name, "Custom Role");
    }

    #[test]
    fn test_update_tenant_config() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test-tenant")).unwrap();
        
        let mut config = TenantConfig::default();
        config.pii_detection_enabled = false;
        
        storage.update_tenant_config(tenant.id, config.clone()).unwrap();
        let retrieved = storage.get_tenant_config(tenant.id).unwrap();
        
        assert!(!retrieved.pii_detection_enabled);
    }
}
