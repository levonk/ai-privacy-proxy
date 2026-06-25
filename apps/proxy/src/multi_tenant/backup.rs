use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{
    RoleDefinition, Tenant, TenantId, User,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::SystemTime;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during backup operations
#[derive(Debug, Error)]
pub enum BackupError {
    #[error("Tenant not found: {0}")]
    TenantNotFound(TenantId),
    
    #[error("Backup not found: {0}")]
    BackupNotFound(Uuid),
    
    #[error("Backup creation failed: {0}")]
    CreationFailed(String),
    
    #[error("Backup restoration failed: {0}")]
    RestorationFailed(String),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Invalid backup data: {0}")]
    InvalidBackupData(String),
}

/// Result type for backup operations
pub type BackupResult<T> = Result<T, BackupError>;

/// Backup status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupStatus {
    /// Backup is in progress
    InProgress,
    /// Backup completed successfully
    Completed,
    /// Backup failed
    Failed,
}

/// Backup metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupMetadata {
    /// Backup ID
    pub id: Uuid,
    
    /// Tenant ID
    pub tenant_id: TenantId,
    
    /// Backup status
    pub status: BackupStatus,
    
    /// Created timestamp
    pub created_at: SystemTime,
    
    /// Completed timestamp
    pub completed_at: Option<SystemTime>,
    
    /// Backup size in bytes
    pub size_bytes: u64,
    
    /// Number of users in backup
    pub user_count: u64,
    
    /// Number of roles in backup
    pub role_count: u64,
    
    /// Whether configuration is included
    pub includes_config: bool,
    
    /// Backup description
    pub description: Option<String>,
    
    /// Error message if failed
    pub error_message: Option<String>,
}

/// Complete tenant backup data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantBackup {
    /// Backup metadata
    pub metadata: BackupMetadata,
    
    /// Tenant data
    pub tenant: Tenant,
    
    /// Users
    pub users: Vec<User>,
    
    /// Roles
    pub roles: Vec<RoleDefinition>,
}

/// Tenant backup manager
pub struct TenantBackupManager {
    storage: TenantStorage,
    backups: Arc<RwLock<HashMap<Uuid, TenantBackup>>>,
    tenant_backups: Arc<RwLock<HashMap<TenantId, Vec<Uuid>>>>,
}

impl TenantBackupManager {
    /// Create a new backup manager
    pub fn new(storage: TenantStorage) -> Self {
        TenantBackupManager {
            storage,
            backups: Arc::new(RwLock::new(HashMap::new())),
            tenant_backups: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a backup for a tenant
    pub fn create_backup(
        &self,
        tenant_id: TenantId,
        description: Option<String>,
        include_config: bool,
    ) -> BackupResult<TenantBackup> {
        // Get tenant data
        let tenant = self.storage.get_tenant(tenant_id)?;
        
        // Get users
        let users = self.storage.list_tenant_users(tenant_id)?;
        
        // Get roles
        let roles = self.storage.list_tenant_roles(tenant_id)?;
        
        // Create backup metadata
        let metadata = BackupMetadata {
            id: Uuid::new_v4(),
            tenant_id,
            status: BackupStatus::InProgress,
            created_at: SystemTime::now(),
            completed_at: None,
            size_bytes: 0, // Will be calculated after serialization
            user_count: users.len() as u64,
            role_count: roles.len() as u64,
            includes_config: include_config,
            description,
            error_message: None,
        };

        // Create backup
        let backup = TenantBackup {
            metadata: metadata.clone(),
            tenant: tenant.clone(),
            users: users.clone(),
            roles: roles.clone(),
        };

        // Serialize to calculate size
        let serialized = serde_json::to_vec(&backup)
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        let size_bytes = serialized.len() as u64;

        // Update metadata with size and completion
        let mut completed_backup = backup;
        completed_backup.metadata.status = BackupStatus::Completed;
        completed_backup.metadata.completed_at = Some(SystemTime::now());
        completed_backup.metadata.size_bytes = size_bytes;

        // Store backup
        {
            let mut backups = self.backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            backups.insert(completed_backup.metadata.id, completed_backup.clone());
        }

        // Add to tenant's backup list
        {
            let mut tenant_backups = self.tenant_backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            tenant_backups
                .entry(tenant_id)
                .or_insert_with(Vec::new)
                .push(completed_backup.metadata.id);
        }

        tracing::info!(
            "Created backup {} for tenant {} ({} bytes)",
            completed_backup.metadata.id,
            tenant_id,
            size_bytes
        );

        Ok(completed_backup)
    }

    /// Restore a backup for a tenant
    pub fn restore_backup(
        &self,
        backup_id: Uuid,
        target_tenant_id: Option<TenantId>,
    ) -> BackupResult<Tenant> {
        let backup = {
            let backups = self.backups.read()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            backups.get(&backup_id)
                .cloned()
                .ok_or(BackupError::BackupNotFound(backup_id))?
        };

        // Determine target tenant
        let target_tenant_id = target_tenant_id.unwrap_or(backup.metadata.tenant_id);

        // Validate target tenant exists
        let target_tenant = self.storage.get_tenant(target_tenant_id)?;

        // Check if target tenant is the same as backup source
        if target_tenant_id != backup.metadata.tenant_id {
            // Cross-tenant restore - validate compatibility
            if target_tenant.status != backup.tenant.status {
                return Err(BackupError::RestorationFailed(
                    "Target tenant status does not match backup".to_string()
                ));
            }
        }

        // Restore users
        for user in &backup.users {
            let mut restored_user = user.clone();
            restored_user.tenant_id = target_tenant_id;
            
            // Try to create user, if exists then update
            match self.storage.create_user(restored_user.clone()) {
                Ok(_) => {},
                Err(StorageError::DuplicateUser(_)) => {
                    // User already exists, update it
                    self.storage.update_user(restored_user)?;
                }
                Err(e) => return Err(BackupError::RestorationFailed(e.to_string())),
            }
        }

        // Restore roles
        for role in &backup.roles {
            let mut restored_role = role.clone();
            restored_role.tenant_id = target_tenant_id;
            
            // Try to create role, if exists then update
            match self.storage.create_role(restored_role.clone()) {
                Ok(_) => {},
                Err(_) => {
                    // Role might already exist, try to update
                    self.storage.update_role(restored_role)?;
                }
            }
        }

        // Restore configuration if included
        if backup.metadata.includes_config {
            self.storage.update_tenant_config(target_tenant_id, backup.tenant.config)?;
        }

        tracing::info!(
            "Restored backup {} to tenant {}",
            backup_id,
            target_tenant_id
        );

        Ok(target_tenant)
    }

    /// Get a backup by ID
    pub fn get_backup(&self, backup_id: Uuid) -> BackupResult<TenantBackup> {
        let backups = self.backups.read()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        backups.get(&backup_id)
            .cloned()
            .ok_or(BackupError::BackupNotFound(backup_id))
    }

    /// Get all backups for a tenant
    pub fn get_tenant_backups(&self, tenant_id: TenantId) -> BackupResult<Vec<TenantBackup>> {
        let tenant_backups = self.tenant_backups.read()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        let backup_ids = tenant_backups.get(&tenant_id)
            .cloned()
            .unwrap_or_default();
        
        let backups = self.backups.read()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        let mut result = Vec::new();
        for backup_id in backup_ids {
            if let Some(backup) = backups.get(&backup_id) {
                result.push(backup.clone());
            }
        }
        
        // Sort by creation time (newest first)
        result.sort_by(|a, b| b.metadata.created_at.cmp(&a.metadata.created_at));
        
        Ok(result)
    }

    /// Get all backups
    pub fn get_all_backups(&self) -> BackupResult<Vec<TenantBackup>> {
        let backups = self.backups.read()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        Ok(backups.values().cloned().collect())
    }

    /// Delete a backup
    pub fn delete_backup(&self, backup_id: Uuid) -> BackupResult<()> {
        let backup = {
            let backups = self.backups.read()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            backups.get(&backup_id)
                .cloned()
                .ok_or(BackupError::BackupNotFound(backup_id))?
        };

        // Remove from backups
        {
            let mut backups = self.backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            backups.remove(&backup_id);
        }

        // Remove from tenant's backup list
        {
            let mut tenant_backups = self.tenant_backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            if let Some(backup_list) = tenant_backups.get_mut(&backup.metadata.tenant_id) {
                backup_list.retain(|id| *id != backup_id);
            }
        }

        tracing::info!("Deleted backup {}", backup_id);
        Ok(())
    }

    /// Delete old backups for a tenant (older than specified days)
    pub fn delete_old_backups(&self, tenant_id: TenantId, days: u64) -> BackupResult<u64> {
        let backups = self.get_tenant_backups(tenant_id)?;
        let cutoff_secs = days * 24 * 60 * 60;
        
        let mut deleted_count = 0;
        for backup in backups {
            if let Ok(age) = backup.metadata.created_at.elapsed() {
                if age.as_secs() > cutoff_secs {
                    self.delete_backup(backup.metadata.id)?;
                    deleted_count += 1;
                }
            }
        }
        
        Ok(deleted_count)
    }

    /// Export a backup to JSON
    pub fn export_backup(&self, backup_id: Uuid) -> BackupResult<String> {
        let backup = self.get_backup(backup_id)?;
        
        serde_json::to_string_pretty(&backup)
            .map_err(|e| BackupError::SerializationError(e.to_string()))
    }

    /// Import a backup from JSON
    pub fn import_backup(&self, json: &str) -> BackupResult<TenantBackup> {
        let backup: TenantBackup = serde_json::from_str(json)
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        // Validate backup data
        if backup.metadata.id == Uuid::nil() {
            return Err(BackupError::InvalidBackupData(
                "Invalid backup ID".to_string()
            ));
        }

        // Store the imported backup
        {
            let mut backups = self.backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            backups.insert(backup.metadata.id, backup.clone());
        }

        // Add to tenant's backup list
        {
            let mut tenant_backups = self.tenant_backups.write()
                .map_err(|e| BackupError::SerializationError(e.to_string()))?;
            
            tenant_backups
                .entry(backup.metadata.tenant_id)
                .or_insert_with(Vec::new)
                .push(backup.metadata.id);
        }

        tracing::info!("Imported backup {}", backup.metadata.id);
        Ok(backup)
    }

    /// Get backup statistics for a tenant
    pub fn get_backup_stats(&self, tenant_id: TenantId) -> BackupResult<BackupStats> {
        let backups = self.get_tenant_backups(tenant_id)?;
        
        let total_count = backups.len() as u64;
        let total_size = backups.iter().map(|b| b.metadata.size_bytes).sum();
        let latest_backup = backups.first().cloned();
        
        Ok(BackupStats {
            total_count,
            total_size_bytes: total_size,
            latest_backup,
        })
    }

    /// Clear all backups
    pub fn clear_all(&self) -> BackupResult<()> {
        let mut backups = self.backups.write()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        let mut tenant_backups = self.tenant_backups.write()
            .map_err(|e| BackupError::SerializationError(e.to_string()))?;
        
        backups.clear();
        tenant_backups.clear();
        
        Ok(())
    }
}

/// Backup statistics
#[derive(Debug, Clone)]
pub struct BackupStats {
    /// Total number of backups
    pub total_count: u64,
    
    /// Total size of all backups in bytes
    pub total_size_bytes: u64,
    
    /// Latest backup (if any)
    pub latest_backup: Option<TenantBackup>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::types::{TenantStatus, TenantConfig};
    use std::collections::HashMap;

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
    fn test_create_backup() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage);
        let backup = manager.create_backup(tenant.id, Some("Test backup".to_string()), true).unwrap();
        
        assert_eq!(backup.metadata.status, BackupStatus::Completed);
        assert_eq!(backup.metadata.tenant_id, tenant.id);
        assert_eq!(backup.metadata.description, Some("Test backup".to_string()));
    }

    #[test]
    fn test_get_backup() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage);
        let backup = manager.create_backup(tenant.id, None, true).unwrap();
        
        let retrieved = manager.get_backup(backup.metadata.id).unwrap();
        assert_eq!(retrieved.metadata.id, backup.metadata.id);
    }

    #[test]
    fn test_get_tenant_backups() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage);
        manager.create_backup(tenant.id, Some("Backup 1".to_string()), true).unwrap();
        manager.create_backup(tenant.id, Some("Backup 2".to_string()), true).unwrap();
        
        let backups = manager.get_tenant_backups(tenant.id).unwrap();
        assert_eq!(backups.len(), 2);
    }

    #[test]
    fn test_delete_backup() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage);
        let backup = manager.create_backup(tenant.id, None, true).unwrap();
        
        manager.delete_backup(backup.metadata.id).unwrap();
        
        let result = manager.get_backup(backup.metadata.id);
        assert!(result.is_err());
    }

    #[test]
    fn test_export_import_backup() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage.clone());
        let backup = manager.create_backup(tenant.id, None, true).unwrap();
        
        let json = manager.export_backup(backup.metadata.id).unwrap();
        
        let manager2 = TenantBackupManager::new(storage);
        let imported = manager2.import_backup(&json).unwrap();
        
        assert_eq!(imported.metadata.id, backup.metadata.id);
        assert_eq!(imported.tenant.name, backup.tenant.name);
    }

    #[test]
    fn test_backup_stats() {
        let storage = TenantStorage::new();
        let tenant = storage.create_tenant(create_test_tenant("test")).unwrap();
        
        let manager = TenantBackupManager::new(storage);
        manager.create_backup(tenant.id, None, true).unwrap();
        
        let stats = manager.get_backup_stats(tenant.id).unwrap();
        assert_eq!(stats.total_count, 1);
        assert!(stats.latest_backup.is_some());
    }
}
