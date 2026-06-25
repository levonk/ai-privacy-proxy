use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::SystemTime;
use uuid::Uuid;

/// Unique identifier for a tenant
pub type TenantId = Uuid;

/// Unique identifier for a user
pub type UserId = Uuid;

/// Unique identifier for a role
pub type RoleId = Uuid;

/// Tenant status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TenantStatus {
    /// Tenant is active and operational
    Active,
    /// Tenant is suspended (temporarily disabled)
    Suspended,
    /// Tenant is marked for deletion
    PendingDeletion,
    /// Tenant has been deleted
    Deleted,
}

impl std::fmt::Display for TenantStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TenantStatus::Active => write!(f, "Active"),
            TenantStatus::Suspended => write!(f, "Suspended"),
            TenantStatus::PendingDeletion => write!(f, "PendingDeletion"),
            TenantStatus::Deleted => write!(f, "Deleted"),
        }
    }
}

/// User role within a tenant
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// Tenant administrator with full access
    Admin,
    /// Regular user with standard access
    User,
    /// Read-only user with limited access
    ReadOnly,
    /// Custom role with specific permissions
    Custom(RoleId),
}

/// Tenant entity representing a company/organization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    /// Unique tenant identifier
    pub id: TenantId,
    /// Tenant name (e.g., company name)
    pub name: String,
    /// Tenant slug for URL routing
    pub slug: String,
    /// Tenant status
    pub status: TenantStatus,
    /// Tenant configuration
    pub config: TenantConfig,
    /// Creation timestamp
    pub created_at: SystemTime,
    /// Last update timestamp
    pub updated_at: SystemTime,
    /// Optional deletion timestamp
    pub deleted_at: Option<SystemTime>,
    /// Maximum number of users allowed
    pub max_users: usize,
    /// Storage quota in bytes
    pub storage_quota_bytes: u64,
    /// Current storage usage in bytes
    pub storage_used_bytes: u64,
    /// Contact email for tenant admin
    pub contact_email: String,
    /// Tenant metadata
    pub metadata: HashMap<String, String>,
}

/// Per-tenant configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantConfig {
    /// Whether PII detection is enabled
    pub pii_detection_enabled: bool,
    /// Whether transformation is enabled
    pub transformation_enabled: bool,
    /// Custom confidence thresholds (overrides global)
    pub confidence_thresholds: Option<HashMap<String, f64>>,
    /// Custom transformation rules
    pub transformation_rules: Option<HashMap<String, String>>,
    /// Allowed PII types for this tenant
    pub allowed_pii_types: Vec<String>,
    /// Blocked PII types for this tenant
    pub blocked_pii_types: Vec<String>,
    /// Custom context rules
    pub context_rules: Option<HashMap<String, Vec<String>>>,
    /// Whether to log PII content (security risk)
    pub log_pii_content: bool,
    /// Custom retention policy in days
    pub retention_days: Option<u32>,
    /// Whether TOON format is enabled
    pub toon_enabled: bool,
    /// Additional tenant-specific settings
    pub settings: HashMap<String, String>,
}

impl Default for TenantConfig {
    fn default() -> Self {
        TenantConfig {
            pii_detection_enabled: true,
            transformation_enabled: true,
            confidence_thresholds: None,
            transformation_rules: None,
            allowed_pii_types: vec![],
            blocked_pii_types: vec![],
            context_rules: None,
            log_pii_content: false,
            retention_days: None,
            toon_enabled: false,
            settings: HashMap::new(),
        }
    }
}

/// User entity representing a person within a tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// Unique user identifier
    pub id: UserId,
    /// Tenant this user belongs to
    pub tenant_id: TenantId,
    /// User's display name
    pub name: String,
    /// User's email address
    pub email: String,
    /// User's role
    pub role: Role,
    /// Whether user is active
    pub active: bool,
    /// Creation timestamp
    pub created_at: SystemTime,
    /// Last update timestamp
    pub updated_at: SystemTime,
    /// Last login timestamp
    pub last_login_at: Option<SystemTime>,
    /// User metadata
    pub metadata: HashMap<String, String>,
}

/// Role entity with custom permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleDefinition {
    /// Unique role identifier
    pub id: RoleId,
    /// Tenant this role belongs to
    pub tenant_id: TenantId,
    /// Role name
    pub name: String,
    /// Role description
    pub description: String,
    /// Permissions granted by this role
    pub permissions: Vec<Permission>,
    /// Creation timestamp
    pub created_at: SystemTime,
}

/// Permission that can be granted to a role
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    /// Read access to PII data
    ReadPII,
    /// Write access to PII data
    WritePII,
    /// Delete access to PII data
    DeletePII,
    /// Access to configuration
    Configure,
    /// Access to analytics
    Analytics,
    /// User management
    ManageUsers,
    /// Tenant administration
    Administer,
    /// Custom permission
    Custom(String),
}

/// Tenant context for request processing
#[derive(Debug, Clone)]
pub struct TenantContext {
    /// Tenant identifier
    pub tenant_id: TenantId,
    /// User identifier (if authenticated)
    pub user_id: Option<UserId>,
    /// User role (if authenticated)
    pub user_role: Option<Role>,
    /// Tenant configuration
    pub config: TenantConfig,
    /// Request metadata
    pub metadata: HashMap<String, String>,
}

impl TenantContext {
    /// Create a new tenant context
    pub fn new(tenant_id: TenantId, config: TenantConfig) -> Self {
        TenantContext {
            tenant_id,
            user_id: None,
            user_role: None,
            config,
            metadata: HashMap::new(),
        }
    }

    /// Create a tenant context with user information
    pub fn with_user(
        tenant_id: TenantId,
        user_id: UserId,
        user_role: Role,
        config: TenantConfig,
    ) -> Self {
        TenantContext {
            tenant_id,
            user_id: Some(user_id),
            user_role: Some(user_role),
            config,
            metadata: HashMap::new(),
        }
    }

    /// Check if user has a specific permission
    pub fn has_permission(&self, permission: Permission) -> bool {
        match self.user_role {
            Some(Role::Admin) => true, // Admin has all permissions
            Some(Role::ReadOnly) => matches!(permission, Permission::ReadPII | Permission::Analytics),
            Some(Role::User) => matches!(
                permission,
                Permission::ReadPII | Permission::WritePII | Permission::Analytics
            ),
            Some(Role::Custom(_)) => false, // Custom roles need role definition lookup
            None => false, // No user = no permissions
        }
    }

    /// Check if PII detection is enabled for this tenant
    pub fn is_pii_detection_enabled(&self) -> bool {
        self.config.pii_detection_enabled
    }

    /// Check if transformation is enabled for this tenant
    pub fn is_transformation_enabled(&self) -> bool {
        self.config.transformation_enabled
    }

    /// Check if TOON format is enabled for this tenant
    pub fn is_toon_enabled(&self) -> bool {
        self.config.toon_enabled
    }
}

/// Tenant usage metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantMetrics {
    /// Tenant identifier
    pub tenant_id: TenantId,
    /// Number of API requests
    pub api_requests: u64,
    /// Number of PII detections
    pub pii_detections: u64,
    /// Number of transformations
    pub transformations: u64,
    /// Total bytes processed
    pub bytes_processed: u64,
    /// Current storage usage
    pub storage_used_bytes: u64,
    /// Number of active users
    pub active_users: u64,
    /// Metrics collection timestamp
    pub collected_at: SystemTime,
}

impl Default for TenantMetrics {
    fn default() -> Self {
        TenantMetrics {
            tenant_id: Uuid::new_v4(),
            api_requests: 0,
            pii_detections: 0,
            transformations: 0,
            bytes_processed: 0,
            storage_used_bytes: 0,
            active_users: 0,
            collected_at: SystemTime::now(),
        }
    }
}

/// Tenant isolation level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolationLevel {
    /// Complete isolation (separate databases)
    Strict,
    /// Schema-level isolation (same DB, separate schemas)
    Schema,
    /// Row-level isolation (same schema, tenant_id column)
    RowLevel,
}

/// Tenant storage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantStorageConfig {
    /// Isolation level for this tenant
    pub isolation_level: IsolationLevel,
    /// Database schema name (for schema-level isolation)
    pub schema_name: Option<String>,
    /// Custom storage path (for strict isolation)
    pub storage_path: Option<String>,
    /// Whether to encrypt data at rest
    pub encrypt_at_rest: bool,
    /// Encryption key ID (if encrypt_at_rest is true)
    pub encryption_key_id: Option<String>,
}

impl Default for TenantStorageConfig {
    fn default() -> Self {
        TenantStorageConfig {
            isolation_level: IsolationLevel::RowLevel,
            schema_name: None,
            storage_path: None,
            encrypt_at_rest: false,
            encryption_key_id: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_config_default() {
        let config = TenantConfig::default();
        assert!(config.pii_detection_enabled);
        assert!(config.transformation_enabled);
        assert!(!config.log_pii_content);
    }

    #[test]
    fn test_tenant_context_new() {
        let tenant_id = Uuid::new_v4();
        let config = TenantConfig::default();
        let context = TenantContext::new(tenant_id, config.clone());
        
        assert_eq!(context.tenant_id, tenant_id);
        assert!(context.user_id.is_none());
        assert!(context.user_role.is_none());
        assert_eq!(context.config.pii_detection_enabled, config.pii_detection_enabled);
    }

    #[test]
    fn test_tenant_context_with_user() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let config = TenantConfig::default();
        let context = TenantContext::with_user(tenant_id, user_id, Role::Admin, config);
        
        assert_eq!(context.tenant_id, tenant_id);
        assert_eq!(context.user_id, Some(user_id));
        assert_eq!(context.user_role, Some(Role::Admin));
    }

    #[test]
    fn test_admin_has_all_permissions() {
        let context = TenantContext::with_user(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Role::Admin,
            TenantConfig::default(),
        );
        
        assert!(context.has_permission(Permission::ReadPII));
        assert!(context.has_permission(Permission::WritePII));
        assert!(context.has_permission(Permission::DeletePII));
        assert!(context.has_permission(Permission::Administer));
    }

    #[test]
    fn test_readonly_limited_permissions() {
        let context = TenantContext::with_user(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Role::ReadOnly,
            TenantConfig::default(),
        );
        
        assert!(context.has_permission(Permission::ReadPII));
        assert!(context.has_permission(Permission::Analytics));
        assert!(!context.has_permission(Permission::WritePII));
        assert!(!context.has_permission(Permission::Administer));
    }

    #[test]
    fn test_user_standard_permissions() {
        let context = TenantContext::with_user(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Role::User,
            TenantConfig::default(),
        );
        
        assert!(context.has_permission(Permission::ReadPII));
        assert!(context.has_permission(Permission::WritePII));
        assert!(context.has_permission(Permission::Analytics));
        assert!(!context.has_permission(Permission::DeletePII));
        assert!(!context.has_permission(Permission::Administer));
    }

    #[test]
    fn test_no_user_no_permissions() {
        let context = TenantContext::new(Uuid::new_v4(), TenantConfig::default());
        
        assert!(!context.has_permission(Permission::ReadPII));
        assert!(!context.has_permission(Permission::Analytics));
    }

    #[test]
    fn test_tenant_metrics_default() {
        let metrics = TenantMetrics::default();
        assert_eq!(metrics.api_requests, 0);
        assert_eq!(metrics.pii_detections, 0);
        assert_eq!(metrics.transformations, 0);
    }

    #[test]
    fn test_tenant_storage_config_default() {
        let config = TenantStorageConfig::default();
        assert_eq!(config.isolation_level, IsolationLevel::RowLevel);
        assert!(!config.encrypt_at_rest);
    }
}
