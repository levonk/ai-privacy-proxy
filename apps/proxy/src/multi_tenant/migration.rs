use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{TenantId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::SystemTime;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during migration operations
#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("Source tenant not found: {0}")]
    SourceTenantNotFound(TenantId),
    
    #[error("Destination tenant not found: {0}")]
    DestinationTenantNotFound(TenantId),
    
    #[error("Migration already in progress for tenant: {0}")]
    MigrationInProgress(TenantId),
    
    #[error("Migration not found: {0}")]
    MigrationNotFound(Uuid),
    
    #[error("Invalid migration state: {0}")]
    InvalidMigrationState(String),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Data validation failed: {0}")]
    DataValidationError(String),
    
    #[error("Migration failed: {0}")]
    MigrationFailed(String),
}

/// Result type for migration operations
pub type MigrationResult<T> = Result<T, MigrationError>;

/// Migration status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationStatus {
    /// Migration is pending
    Pending,
    /// Migration is in progress
    InProgress,
    /// Migration completed successfully
    Completed,
    /// Migration failed
    Failed,
    /// Migration was rolled back
    RolledBack,
}

/// Migration type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationType {
    /// Full tenant migration
    Full,
    /// User data migration only
    UsersOnly,
    /// Configuration migration only
    ConfigOnly,
    /// Partial migration (custom)
    Partial,
}

/// Migration plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationPlan {
    /// Migration ID
    pub id: Uuid,
    
    /// Source tenant ID
    pub source_tenant_id: TenantId,
    
    /// Destination tenant ID
    pub destination_tenant_id: TenantId,
    
    /// Migration type
    pub migration_type: MigrationType,
    
    /// Migration status
    pub status: MigrationStatus,
    
    /// Whether to validate data before migration
    pub validate_data: bool,
    
    /// Whether to create a backup before migration
    pub create_backup: bool,
    
    /// Migration options
    pub options: MigrationOptions,
    
    /// Created timestamp
    pub created_at: std::time::SystemTime,
    
    /// Started timestamp
    pub started_at: Option<std::time::SystemTime>,
    
    /// Completed timestamp
    pub completed_at: Option<std::time::SystemTime>,
    
    /// Error message if failed
    pub error_message: Option<String>,
    
    /// Migration statistics
    pub stats: MigrationStats,
}

/// Migration options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationOptions {
    /// Whether to migrate users
    pub migrate_users: bool,
    
    /// Whether to migrate configuration
    pub migrate_config: bool,
    
    /// Whether to migrate roles
    pub migrate_roles: bool,
    
    /// Whether to preserve user IDs
    pub preserve_user_ids: bool,
    
    /// Whether to preserve role IDs
    pub preserve_role_ids: bool,
    
    /// Custom field mappings
    pub field_mappings: HashMap<String, String>,
}

impl Default for MigrationOptions {
    fn default() -> Self {
        MigrationOptions {
            migrate_users: true,
            migrate_config: true,
            migrate_roles: true,
            preserve_user_ids: false,
            preserve_role_ids: false,
            field_mappings: HashMap::new(),
        }
    }
}

/// Migration statistics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MigrationStats {
    /// Number of users migrated
    pub users_migrated: u64,
    
    /// Number of roles migrated
    pub roles_migrated: u64,
    
    /// Number of configuration items migrated
    pub config_items_migrated: u64,
    
    /// Number of errors encountered
    pub errors_encountered: u64,
    
    /// Total bytes migrated
    pub bytes_migrated: u64,
    
    /// Migration duration in seconds
    pub duration_secs: Option<f64>,
}

/// Tenant migration manager
pub struct TenantMigrationManager {
    storage: TenantStorage,
    active_migrations: Arc<RwLock<HashMap<TenantId, Uuid>>>,
    migration_history: Arc<RwLock<HashMap<Uuid, MigrationPlan>>>,
}

impl TenantMigrationManager {
    /// Create a new migration manager
    pub fn new(storage: TenantStorage) -> Self {
        TenantMigrationManager {
            storage,
            active_migrations: Arc::new(RwLock::new(HashMap::new())),
            migration_history: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a migration plan
    pub fn create_migration_plan(
        &self,
        source_tenant_id: TenantId,
        destination_tenant_id: TenantId,
        migration_type: MigrationType,
        options: Option<MigrationOptions>,
    ) -> MigrationResult<MigrationPlan> {
        // Validate tenants exist
        self.storage.get_tenant(source_tenant_id)?;
        self.storage.get_tenant(destination_tenant_id)?;

        // Check if there's an active migration for source tenant
        let active = self.active_migrations.read()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        if active.contains_key(&source_tenant_id) {
            return Err(MigrationError::MigrationInProgress(source_tenant_id));
        }

        let plan = MigrationPlan {
            id: Uuid::new_v4(),
            source_tenant_id,
            destination_tenant_id,
            migration_type,
            status: MigrationStatus::Pending,
            validate_data: true,
            create_backup: true,
            options: options.unwrap_or_default(),
            created_at: std::time::SystemTime::now(),
            started_at: None,
            completed_at: None,
            error_message: None,
            stats: MigrationStats::default(),
        };

        // Store the plan
        let mut history = self.migration_history.write()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        history.insert(plan.id, plan.clone());

        Ok(plan)
    }

    /// Execute a migration plan
    pub fn execute_migration(&self, migration_id: Uuid) -> MigrationResult<MigrationPlan> {
        let mut plan = {
            let history = self.migration_history.read()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            
            history.get(&migration_id)
                .cloned()
                .ok_or(MigrationError::MigrationNotFound(migration_id))?
        };

        // Check if migration can be executed
        if plan.status != MigrationStatus::Pending {
            return Err(MigrationError::InvalidMigrationState(
                format!("Migration status is {:?}", plan.status)
            ));
        }

        // Mark as in progress
        plan.status = MigrationStatus::InProgress;
        plan.started_at = Some(std::time::SystemTime::now());
        
        // Register as active migration
        {
            let mut active = self.active_migrations.write()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            active.insert(plan.source_tenant_id, migration_id);
        }

        // Update plan in history
        {
            let mut history = self.migration_history.write()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            history.insert(migration_id, plan.clone());
        }

        // Execute migration
        let result = self.perform_migration(&mut plan);

        // Unregister active migration
        {
            let mut active = self.active_migrations.write()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            active.remove(&plan.source_tenant_id);
        }

        // Update final status
        match result {
            Ok(_) => {
                plan.status = MigrationStatus::Completed;
                plan.completed_at = Some(std::time::SystemTime::now());
                
                if let (Some(started), Some(completed)) = (plan.started_at, plan.completed_at) {
                    let duration = completed.duration_since(started).unwrap_or_default();
                    plan.stats.duration_secs = Some(duration.as_secs_f64());
                }
            }
            Err(ref e) => {
                plan.status = MigrationStatus::Failed;
                plan.completed_at = Some(std::time::SystemTime::now());
                plan.error_message = Some(e.to_string());
                plan.stats.errors_encountered += 1;
            }
        }

        // Update plan in history
        {
            let mut history = self.migration_history.write()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            history.insert(migration_id, plan.clone());
        }

        match result {
            Ok(_) => Ok(plan),
            Err(e) => Err(e),
        }
    }

    /// Perform the actual migration
    fn perform_migration(&self, plan: &mut MigrationPlan) -> MigrationResult<()> {
        // Validate data if requested
        if plan.validate_data {
            self.validate_migration_data(plan)?;
        }

        // Create backup if requested
        if plan.create_backup {
            // TODO: Implement backup creation
            tracing::info!("Creating backup before migration");
        }

        // Migrate users if requested
        if plan.options.migrate_users {
            self.migrate_users(plan)?;
        }

        // Migrate configuration if requested
        if plan.options.migrate_config {
            self.migrate_config(plan)?;
        }

        // Migrate roles if requested
        if plan.options.migrate_roles {
            self.migrate_roles(plan)?;
        }

        Ok(())
    }

    /// Validate migration data
    fn validate_migration_data(&self, plan: &MigrationPlan) -> MigrationResult<()> {
        // Check source tenant exists
        self.storage.get_tenant(plan.source_tenant_id)?;
        
        // Check destination tenant exists
        self.storage.get_tenant(plan.destination_tenant_id)?;

        // Validate source users
        let source_users = self.storage.list_tenant_users(plan.source_tenant_id)?;
        for user in &source_users {
            if user.email.is_empty() {
                return Err(MigrationError::DataValidationError(
                    format!("User {} has empty email", user.id)
                ));
            }
        }

        Ok(())
    }

    /// Migrate users
    fn migrate_users(&self, plan: &mut MigrationPlan) -> MigrationResult<()> {
        let source_users = self.storage.list_tenant_users(plan.source_tenant_id)?;
        
        for user in source_users {
            let mut migrated_user = user.clone();
            migrated_user.tenant_id = plan.destination_tenant_id;
            
            if !plan.options.preserve_user_ids {
                migrated_user.id = Uuid::new_v4();
            }

            self.storage.create_user(migrated_user)?;
            plan.stats.users_migrated += 1;
        }

        Ok(())
    }

    /// Migrate configuration
    fn migrate_config(&self, plan: &mut MigrationPlan) -> MigrationResult<()> {
        let source_tenant = self.storage.get_tenant(plan.source_tenant_id)?;
        let config = source_tenant.config;
        
        self.storage.update_tenant_config(plan.destination_tenant_id, config)?;
        plan.stats.config_items_migrated += 1;

        Ok(())
    }

    /// Migrate roles
    fn migrate_roles(&self, plan: &mut MigrationPlan) -> MigrationResult<()> {
        let source_roles = self.storage.list_tenant_roles(plan.source_tenant_id)?;
        
        for role in source_roles {
            let mut migrated_role = role.clone();
            migrated_role.tenant_id = plan.destination_tenant_id;
            
            if !plan.options.preserve_role_ids {
                migrated_role.id = Uuid::new_v4();
            }

            self.storage.create_role(migrated_role)?;
            plan.stats.roles_migrated += 1;
        }

        Ok(())
    }

    /// Rollback a migration
    pub fn rollback_migration(&self, migration_id: Uuid) -> MigrationResult<MigrationPlan> {
        let mut plan = {
            let history = self.migration_history.read()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            
            history.get(&migration_id)
                .cloned()
                .ok_or(MigrationError::MigrationNotFound(migration_id))?
        };

        if plan.status != MigrationStatus::Completed {
            return Err(MigrationError::InvalidMigrationState(
                "Can only rollback completed migrations".to_string()
            ));
        }

        // TODO: Implement actual rollback logic
        // This would involve:
        // 1. Restoring from backup if created
        // 2. Removing migrated users
        // 3. Restoring original configuration
        // 4. Removing migrated roles

        plan.status = MigrationStatus::RolledBack;
        plan.completed_at = Some(std::time::SystemTime::now());

        // Update plan in history
        {
            let mut history = self.migration_history.write()
                .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
            history.insert(migration_id, plan.clone());
        }

        Ok(plan)
    }

    /// Get a migration plan
    pub fn get_migration(&self, migration_id: Uuid) -> MigrationResult<MigrationPlan> {
        let history = self.migration_history.read()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        history.get(&migration_id)
            .cloned()
            .ok_or(MigrationError::MigrationNotFound(migration_id))
    }

    /// Get all migrations for a tenant
    pub fn get_tenant_migrations(&self, tenant_id: TenantId) -> MigrationResult<Vec<MigrationPlan>> {
        let history = self.migration_history.read()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        Ok(history
            .values()
            .filter(|p| p.source_tenant_id == tenant_id || p.destination_tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// Get all migrations
    pub fn get_all_migrations(&self) -> MigrationResult<Vec<MigrationPlan>> {
        let history = self.migration_history.read()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        Ok(history.values().cloned().collect())
    }

    /// Clear migration history
    pub fn clear_history(&self) -> MigrationResult<()> {
        let mut history = self.migration_history.write()
            .map_err(|e| MigrationError::MigrationFailed(e.to_string()))?;
        
        history.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::types::{Tenant, TenantStatus, TenantConfig};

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

    #[test]
    fn test_create_migration_plan() {
        let storage = TenantStorage::new();
        let source = storage.create_tenant(create_test_tenant("source")).unwrap();
        let dest = storage.create_tenant(create_test_tenant("dest")).unwrap();
        
        let manager = TenantMigrationManager::new(storage);
        let plan = manager.create_migration_plan(
            source.id,
            dest.id,
            MigrationType::Full,
            None,
        ).unwrap();
        
        assert_eq!(plan.status, MigrationStatus::Pending);
        assert_eq!(plan.source_tenant_id, source.id);
        assert_eq!(plan.destination_tenant_id, dest.id);
    }

    #[test]
    fn test_create_migration_plan_invalid_tenant() {
        let storage = TenantStorage::new();
        let source = storage.create_tenant(create_test_tenant("source")).unwrap();
        let invalid_id = Uuid::new_v4();
        
        let manager = TenantMigrationManager::new(storage);
        let result = manager.create_migration_plan(
            source.id,
            invalid_id,
            MigrationType::Full,
            None,
        );
        
        assert!(result.is_err());
    }

    #[test]
    fn test_get_migration() {
        let storage = TenantStorage::new();
        let source = storage.create_tenant(create_test_tenant("source")).unwrap();
        let dest = storage.create_tenant(create_test_tenant("dest")).unwrap();
        
        let manager = TenantMigrationManager::new(storage);
        let plan = manager.create_migration_plan(
            source.id,
            dest.id,
            MigrationType::Full,
            None,
        ).unwrap();
        
        let retrieved = manager.get_migration(plan.id).unwrap();
        assert_eq!(retrieved.id, plan.id);
    }

    #[test]
    fn test_migration_options_default() {
        let options = MigrationOptions::default();
        
        assert!(options.migrate_users);
        assert!(options.migrate_config);
        assert!(options.migrate_roles);
        assert!(!options.preserve_user_ids);
        assert!(!options.preserve_role_ids);
    }

    #[test]
    fn test_migration_stats_default() {
        let stats = MigrationStats::default();
        
        assert_eq!(stats.users_migrated, 0);
        assert_eq!(stats.roles_migrated, 0);
        assert_eq!(stats.config_items_migrated, 0);
        assert_eq!(stats.errors_encountered, 0);
    }
}
