use crate::multi_tenant::config::ConfigError;
use crate::multi_tenant::lifecycle::LifecycleError;
use crate::multi_tenant::types::{
    Permission, Role, RoleDefinition, Tenant, TenantConfig, TenantId, User,
};
use regex::Regex;
use std::collections::HashSet;
use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during validation operations
#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Invalid tenant name: {0}")]
    InvalidTenantName(String),
    
    #[error("Invalid tenant slug: {0}")]
    InvalidTenantSlug(String),
    
    #[error("Invalid email: {0}")]
    InvalidEmail(String),
    
    #[error("Invalid user name: {0}")]
    InvalidUserName(String),
    
    #[error("Invalid role name: {0}")]
    InvalidRoleName(String),
    
    #[error("Invalid permission: {0}")]
    InvalidPermission(String),
    
    #[error("Configuration validation failed: {0}")]
    ConfigError(#[from] ConfigError),
    
    #[error("Lifecycle validation failed: {0}")]
    LifecycleError(#[from] LifecycleError),
    
    #[error("Validation rule failed: {0}")]
    RuleFailed(String),
}

/// Result type for validation operations
pub type ValidationResult<T> = Result<T, ValidationError>;

/// Tenant validator
pub struct TenantValidator {
    /// Reserved tenant slugs
    reserved_slugs: Arc<HashSet<String>>,
    
    /// Email validation regex
    email_regex: Regex,
}

impl TenantValidator {
    /// Create a new tenant validator
    pub fn new() -> Self {
        let mut reserved_slugs = HashSet::new();
        reserved_slugs.insert("www".to_string());
        reserved_slugs.insert("api".to_string());
        reserved_slugs.insert("admin".to_string());
        reserved_slugs.insert("system".to_string());
        reserved_slugs.insert("default".to_string());
        reserved_slugs.insert("public".to_string());
        reserved_slugs.insert("private".to_string());
        
        // Email regex pattern
        let email_regex = Regex::new(
            r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"
        ).expect("Invalid email regex");
        
        TenantValidator {
            reserved_slugs: Arc::new(reserved_slugs),
            email_regex,
        }
    }

    /// Validate a tenant
    pub fn validate_tenant(&self, tenant: &Tenant) -> ValidationResult<()> {
        self.validate_tenant_name(&tenant.name)?;
        self.validate_tenant_slug(&tenant.slug)?;
        self.validate_email(&tenant.contact_email)?;
        self.validate_tenant_config(&tenant.config)?;
        
        Ok(())
    }

    /// Validate tenant name
    pub fn validate_tenant_name(&self, name: &str) -> ValidationResult<()> {
        if name.is_empty() {
            return Err(ValidationError::InvalidTenantName(
                "Tenant name cannot be empty".to_string()
            ));
        }

        if name.len() > 200 {
            return Err(ValidationError::InvalidTenantName(
                "Tenant name too long (max 200 characters)".to_string()
            ));
        }

        if name.chars().any(|c| c.is_control()) {
            return Err(ValidationError::InvalidTenantName(
                "Tenant name contains control characters".to_string()
            ));
        }

        Ok(())
    }

    /// Validate tenant slug
    pub fn validate_tenant_slug(&self, slug: &str) -> ValidationResult<()> {
        if slug.is_empty() {
            return Err(ValidationError::InvalidTenantSlug(
                "Tenant slug cannot be empty".to_string()
            ));
        }

        if slug.len() > 100 {
            return Err(ValidationError::InvalidTenantSlug(
                "Tenant slug too long (max 100 characters)".to_string()
            ));
        }

        if !slug.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(ValidationError::InvalidTenantSlug(
                "Tenant slug can only contain alphanumeric characters, hyphens, and underscores".to_string()
            ));
        }

        if self.reserved_slugs.contains(slug) {
            return Err(ValidationError::InvalidTenantSlug(
                format!("Tenant slug '{}' is reserved", slug)
            ));
        }

        if slug.starts_with('-') || slug.ends_with('-') {
            return Err(ValidationError::InvalidTenantSlug(
                "Tenant slug cannot start or end with a hyphen".to_string()
            ));
        }

        if slug.starts_with('_') || slug.ends_with('_') {
            return Err(ValidationError::InvalidTenantSlug(
                "Tenant slug cannot start or end with an underscore".to_string()
            ));
        }

        Ok(())
    }

    /// Validate email address
    pub fn validate_email(&self, email: &str) -> ValidationResult<()> {
        if email.is_empty() {
            return Err(ValidationError::InvalidEmail(
                "Email cannot be empty".to_string()
            ));
        }

        if email.len() > 254 {
            return Err(ValidationError::InvalidEmail(
                "Email too long (max 254 characters)".to_string()
            ));
        }

        if !self.email_regex.is_match(email) {
            return Err(ValidationError::InvalidEmail(
                "Invalid email format".to_string()
            ));
        }

        Ok(())
    }

    /// Validate tenant configuration
    pub fn validate_tenant_config(&self, config: &TenantConfig) -> ValidationResult<()> {
        // Security check: log_pii_content should be false in production
        if config.log_pii_content {
            tracing::warn!("Tenant has log_pii_content enabled - security risk");
        }

        // Validate retention days
        if let Some(days) = config.retention_days {
            if days == 0 {
                return Err(ValidationError::RuleFailed(
                    "Retention days cannot be zero".to_string()
                ));
            }
            if days > 3650 {
                return Err(ValidationError::RuleFailed(
                    "Retention days too large (max 3650 days = 10 years)".to_string()
                ));
            }
        }

        // Validate confidence thresholds
        if let Some(thresholds) = &config.confidence_thresholds {
            for (key, value) in thresholds {
                if *value < 0.0 || *value > 1.0 {
                    return Err(ValidationError::RuleFailed(
                        format!("Invalid confidence threshold for {}: {}", key, value)
                    ));
                }
            }
        }

        Ok(())
    }

    /// Add a reserved slug
    pub fn add_reserved_slug(&mut self, slug: String) {
        let mut reserved = Arc::make_mut(&mut self.reserved_slugs);
        reserved.insert(slug);
    }

    /// Remove a reserved slug
    pub fn remove_reserved_slug(&mut self, slug: &str) {
        let mut reserved = Arc::make_mut(&mut self.reserved_slugs);
        reserved.remove(slug);
    }
}

impl Default for TenantValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// User validator
pub struct UserValidator {
    tenant_validator: TenantValidator,
}

impl UserValidator {
    /// Create a new user validator
    pub fn new() -> Self {
        UserValidator {
            tenant_validator: TenantValidator::new(),
        }
    }

    /// Validate a user
    pub fn validate_user(&self, user: &User) -> ValidationResult<()> {
        self.validate_user_name(&user.name)?;
        self.tenant_validator.validate_email(&user.email)?;
        self.validate_user_role(&user.role)?;
        
        Ok(())
    }

    /// Validate user name
    pub fn validate_user_name(&self, name: &str) -> ValidationResult<()> {
        if name.is_empty() {
            return Err(ValidationError::InvalidUserName(
                "User name cannot be empty".to_string()
            ));
        }

        if name.len() > 100 {
            return Err(ValidationError::InvalidUserName(
                "User name too long (max 100 characters)".to_string()
            ));
        }

        if name.chars().any(|c| c.is_control()) {
            return Err(ValidationError::InvalidUserName(
                "User name contains control characters".to_string()
            ));
        }

        Ok(())
    }

    /// Validate user role
    pub fn validate_user_role(&self, role: &Role) -> ValidationResult<()> {
        match role {
            Role::Admin | Role::User | Role::ReadOnly => Ok(()),
            Role::Custom(_) => Ok(()), // Custom roles are validated separately
        }
    }
}

impl Default for UserValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Role validator
pub struct RoleValidator;

impl RoleValidator {
    /// Create a new role validator
    pub fn new() -> Self {
        RoleValidator
    }

    /// Validate a role definition
    pub fn validate_role(&self, role: &RoleDefinition) -> ValidationResult<()> {
        self.validate_role_name(&role.name)?;
        self.validate_role_description(&role.description)?;
        self.validate_permissions(&role.permissions)?;
        
        Ok(())
    }

    /// Validate role name
    pub fn validate_role_name(&self, name: &str) -> ValidationResult<()> {
        if name.is_empty() {
            return Err(ValidationError::InvalidRoleName(
                "Role name cannot be empty".to_string()
            ));
        }

        if name.len() > 100 {
            return Err(ValidationError::InvalidRoleName(
                "Role name too long (max 100 characters)".to_string()
            ));
        }

        if name.chars().any(|c| c.is_control()) {
            return Err(ValidationError::InvalidRoleName(
                "Role name contains control characters".to_string()
            ));
        }

        Ok(())
    }

    /// Validate role description
    pub fn validate_role_description(&self, description: &str) -> ValidationResult<()> {
        if description.len() > 500 {
            return Err(ValidationError::RuleFailed(
                "Role description too long (max 500 characters)".to_string()
            ));
        }

        Ok(())
    }

    /// Validate permissions
    pub fn validate_permissions(&self, permissions: &[Permission]) -> ValidationResult<()> {
        // Check for duplicate permissions
        let mut seen = HashSet::new();
        for permission in permissions {
            if !seen.insert(permission) {
                return Err(ValidationError::InvalidPermission(
                    format!("Duplicate permission: {:?}", permission)
                ));
            }
        }

        Ok(())
    }
}

impl Default for RoleValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Permission validator
pub struct PermissionValidator;

impl PermissionValidator {
    /// Create a new permission validator
    pub fn new() -> Self {
        PermissionValidator
    }

    /// Validate a permission
    pub fn validate_permission(&self, permission: &Permission) -> ValidationResult<()> {
        match permission {
            Permission::ReadPII
            | Permission::WritePII
            | Permission::DeletePII
            | Permission::Configure
            | Permission::Analytics
            | Permission::ManageUsers
            | Permission::Administer => Ok(()),
            Permission::Custom(name) => {
                if name.is_empty() {
                    return Err(ValidationError::InvalidPermission(
                        "Custom permission name cannot be empty".to_string()
                    ));
                }
                if name.len() > 100 {
                    return Err(ValidationError::InvalidPermission(
                        "Custom permission name too long (max 100 characters)".to_string()
                    ));
                }
                Ok(())
            }
        }
    }

    /// Check if a permission is safe to grant
    pub fn is_safe_permission(&self, permission: &Permission) -> bool {
        match permission {
            Permission::ReadPII | Permission::Analytics => true,
            Permission::WritePII | Permission::DeletePII | Permission::Configure => false,
            Permission::ManageUsers | Permission::Administer => false,
            Permission::Custom(_) => false, // Custom permissions require review
        }
    }
}

impl Default for PermissionValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation rule
pub trait ValidationRule<T> {
    fn validate(&self, value: &T) -> ValidationResult<()>;
}

/// Composite validator that runs multiple validators
pub struct CompositeValidator<T> {
    validators: Vec<Box<dyn ValidationRule<T>>>,
}

impl<T> CompositeValidator<T> {
    /// Create a new composite validator
    pub fn new() -> Self {
        CompositeValidator {
            validators: Vec::new(),
        }
    }

    /// Add a validator
    pub fn add_validator(&mut self, validator: Box<dyn ValidationRule<T>>) {
        self.validators.push(validator);
    }

    /// Validate with all validators
    pub fn validate(&self, value: &T) -> ValidationResult<()> {
        for validator in &self.validators {
            validator.validate(value)?;
        }
        Ok(())
    }
}

impl<T> Default for CompositeValidator<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation result with details
#[derive(Debug, Clone)]
pub struct ValidationDetails {
    /// Whether validation passed
    pub passed: bool,
    
    /// Validation errors
    pub errors: Vec<String>,
    
    /// Validation warnings
    pub warnings: Vec<String>,
}

impl ValidationDetails {
    /// Create a new validation result
    pub fn new() -> Self {
        ValidationDetails {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Add an error
    pub fn add_error(&mut self, error: String) {
        self.passed = false;
        self.errors.push(error);
    }

    /// Add a warning
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    /// Check if validation passed
    pub fn is_valid(&self) -> bool {
        self.passed
    }
}

impl Default for ValidationDetails {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn test_validate_tenant_name() {
        let validator = TenantValidator::new();
        
        assert!(validator.validate_tenant_name("Valid Name").is_ok());
        assert!(validator.validate_tenant_name("").is_err());
        assert!(validator.validate_tenant_name(&"a".repeat(201)).is_err());
    }

    #[test]
    fn test_validate_tenant_slug() {
        let validator = TenantValidator::new();
        
        assert!(validator.validate_tenant_slug("valid-slug").is_ok());
        assert!(validator.validate_tenant_slug("valid_slug").is_ok());
        assert!(validator.validate_tenant_slug("").is_err());
        assert!(validator.validate_tenant_slug("invalid slug").is_err());
        assert!(validator.validate_tenant_slug("admin").is_err()); // Reserved
        assert!(validator.validate_tenant_slug("-invalid").is_err());
        assert!(validator.validate_tenant_slug("invalid-").is_err());
    }

    #[test]
    fn test_validate_email() {
        let validator = TenantValidator::new();
        
        assert!(validator.validate_email("user@example.com").is_ok());
        assert!(validator.validate_email("").is_err());
        assert!(validator.validate_email("invalid-email").is_err());
        assert!(validator.validate_email(&"a".repeat(255)).is_err());
    }

    #[test]
    fn test_validate_user() {
        let validator = UserValidator::new();
        
        let user = User {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            name: "Valid User".to_string(),
            email: "user@example.com".to_string(),
            role: Role::User,
            active: true,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            last_login_at: None,
            metadata: std::collections::HashMap::new(),
        };
        
        assert!(validator.validate_user(&user).is_ok());
    }

    #[test]
    fn test_validate_role() {
        let validator = RoleValidator::new();
        
        let role = RoleDefinition {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            name: "Custom Role".to_string(),
            description: "A custom role".to_string(),
            permissions: vec![Permission::ReadPII, Permission::Analytics],
            created_at: SystemTime::now(),
        };
        
        assert!(validator.validate_role(&role).is_ok());
    }

    #[test]
    fn test_validate_permissions() {
        let validator = RoleValidator::new();
        
        // Valid - no duplicates
        assert!(validator.validate_permissions(&[
            Permission::ReadPII,
            Permission::WritePII,
        ]).is_ok());
        
        // Invalid - duplicates
        assert!(validator.validate_permissions(&[
            Permission::ReadPII,
            Permission::ReadPII,
        ]).is_err());
    }

    #[test]
    fn test_is_safe_permission() {
        let validator = PermissionValidator::new();
        
        assert!(validator.is_safe_permission(&Permission::ReadPII));
        assert!(validator.is_safe_permission(&Permission::Analytics));
        assert!(!validator.is_safe_permission(&Permission::WritePII));
        assert!(!validator.is_safe_permission(&Permission::Administer));
    }

    #[test]
    fn test_validation_details() {
        let mut details = ValidationDetails::new();
        
        assert!(details.is_valid());
        
        details.add_error("Error 1".to_string());
        assert!(!details.is_valid());
        assert_eq!(details.errors.len(), 1);
        
        details.add_warning("Warning 1".to_string());
        assert_eq!(details.warnings.len(), 1);
    }

    #[test]
    fn test_reserved_slugs() {
        let mut validator = TenantValidator::new();
        
        assert!(validator.validate_tenant_slug("www").is_err());
        
        validator.remove_reserved_slug("www");
        assert!(validator.validate_tenant_slug("www").is_ok());
        
        validator.add_reserved_slug("custom".to_string());
        assert!(validator.validate_tenant_slug("custom").is_err());
    }
}
