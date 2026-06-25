use crate::multi_tenant::types::{TenantContext, TenantId, TenantStorageConfig, IsolationLevel};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during isolation operations
#[derive(Debug, Error)]
pub enum IsolationError {
    #[error("Isolation violation: {0}")]
    IsolationViolation(String),
    
    #[error("Cross-tenant access attempt: tenant {0} accessing {1}")]
    CrossTenantAccess(TenantId, TenantId),
    
    #[error("Data leak detected: {0}")]
    DataLeak(String),
    
    #[error("Configuration isolation error: {0}")]
    ConfigIsolationError(String),
    
    #[error("Storage isolation error: {0}")]
    StorageIsolationError(String),
}

/// Result type for isolation operations
pub type IsolationResult<T> = Result<T, IsolationError>;

/// Tenant isolation enforcer
pub struct TenantIsolation {
    /// Storage configurations per tenant
    storage_configs: Arc<RwLock<HashMap<TenantId, TenantStorageConfig>>>,
    
    /// Whether strict isolation is enabled
    strict_mode: bool,
}

impl TenantIsolation {
    /// Create a new tenant isolation enforcer
    pub fn new(strict_mode: bool) -> Self {
        TenantIsolation {
            storage_configs: Arc::new(RwLock::new(HashMap::new())),
            strict_mode,
        }
    }

    /// Create with default (non-strict) mode
    pub fn default() -> Self {
        Self::new(false)
    }

    /// Set storage configuration for a tenant
    pub fn set_storage_config(
        &self,
        tenant_id: TenantId,
        config: TenantStorageConfig,
    ) -> IsolationResult<()> {
        let mut configs = self.storage_configs.write()
            .map_err(|e| IsolationError::StorageIsolationError(e.to_string()))?;
        
        configs.insert(tenant_id, config);
        Ok(())
    }

    /// Get storage configuration for a tenant
    pub fn get_storage_config(
        &self,
        tenant_id: TenantId,
    ) -> IsolationResult<TenantStorageConfig> {
        let configs = self.storage_configs.read()
            .map_err(|e| IsolationError::StorageIsolationError(e.to_string()))?;
        
        configs.get(&tenant_id)
            .cloned()
            .ok_or_else(|| IsolationError::StorageIsolationError(
                format!("No storage config for tenant {}", tenant_id)
            ))
    }

    /// Verify that data access is within tenant boundaries
    pub fn verify_data_access(
        &self,
        context: &TenantContext,
        data_tenant_id: TenantId,
    ) -> IsolationResult<()> {
        if context.tenant_id != data_tenant_id {
            if self.strict_mode {
                return Err(IsolationError::CrossTenantAccess(
                    context.tenant_id,
                    data_tenant_id,
                ));
            } else {
                tracing::warn!(
                    "Cross-tenant access attempt: {} accessing {}",
                    context.tenant_id,
                    data_tenant_id
                );
            }
        }
        Ok(())
    }

    /// Verify that configuration access is within tenant boundaries
    pub fn verify_config_access(
        &self,
        context: &TenantContext,
        config_tenant_id: TenantId,
    ) -> IsolationResult<()> {
        if context.tenant_id != config_tenant_id {
            return Err(IsolationError::ConfigIsolationError(
                format!(
                    "Tenant {} attempting to access config for tenant {}",
                    context.tenant_id, config_tenant_id
                ),
            ));
        }
        Ok(())
    }

    /// Check if data isolation is enforced for a tenant
    pub fn is_data_isolation_enforced(&self, tenant_id: TenantId) -> IsolationResult<bool> {
        let config = self.get_storage_config(tenant_id)?;
        Ok(matches!(
            config.isolation_level,
            IsolationLevel::Strict | IsolationLevel::Schema
        ))
    }

    /// Sanitize data for cross-tenant logging (remove tenant-specific info)
    pub fn sanitize_for_logging(&self, data: &str, tenant_id: TenantId) -> String {
        if self.strict_mode {
            // In strict mode, completely remove tenant identifiers
            data.replace(&tenant_id.to_string(), "[TENANT_ID]")
                .replace(&format!("tenant_{}", tenant_id), "[TENANT_REF]")
        } else {
            // In non-strict mode, just add a marker
            format!("[TENANT:{}] {}", tenant_id, data)
        }
    }

    /// Validate that no cross-tenant data leakage occurred
    pub fn validate_no_leakage(
        &self,
        source_tenant: TenantId,
        data: &str,
    ) -> IsolationResult<()> {
        // Check for other tenant IDs in the data
        let configs = self.storage_configs.read()
            .map_err(|e| IsolationError::StorageIsolationError(e.to_string()))?;
        
        for other_tenant_id in configs.keys() {
            if *other_tenant_id != source_tenant {
                let tenant_str = other_tenant_id.to_string();
                if data.contains(&tenant_str) {
                    return Err(IsolationError::DataLeak(
                        format!(
                            "Data from tenant {} contains reference to tenant {}",
                            source_tenant, other_tenant_id
                        ),
                    ));
                }
            }
        }
        
        Ok(())
    }

    /// Enforce isolation on a data structure
    pub fn enforce_isolation<T>(
        &self,
        context: &TenantContext,
        data: &T,
        tenant_extractor: &dyn Fn(&T) -> TenantId,
    ) -> IsolationResult<()> {
        let data_tenant_id = tenant_extractor(data);
        self.verify_data_access(context, data_tenant_id)
    }

    /// Create a tenant-scoped key for storage
    pub fn scoped_key(&self, tenant_id: TenantId, key: &str) -> String {
        format!("tenant:{}:{}", tenant_id, key)
    }

    /// Extract tenant ID from a scoped key
    pub fn extract_tenant_from_key(&self, key: &str) -> Option<TenantId> {
        if key.starts_with("tenant:") {
            let parts: Vec<&str> = key.split(':').collect();
            if parts.len() >= 2 {
                return uuid::Uuid::parse_str(parts[1]).ok();
            }
        }
        None
    }

    /// Clear all storage configurations
    pub fn clear_all(&self) -> IsolationResult<()> {
        let mut configs = self.storage_configs.write()
            .map_err(|e| IsolationError::StorageIsolationError(e.to_string()))?;
        
        configs.clear();
        Ok(())
    }
}

impl Default for TenantIsolation {
    fn default() -> Self {
        Self::default()
    }
}

/// Data isolation validator for PII data
pub struct DataIsolationValidator {
    isolation: TenantIsolation,
}

impl DataIsolationValidator {
    /// Create a new data isolation validator
    pub fn new(isolation: TenantIsolation) -> Self {
        DataIsolationValidator { isolation }
    }

    /// Validate PII data isolation
    pub fn validate_pii_isolation(
        &self,
        context: &TenantContext,
        pii_data: &str,
        source_tenant_id: TenantId,
    ) -> IsolationResult<()> {
        // Verify the data belongs to the correct tenant
        self.isolation.verify_data_access(context, source_tenant_id)?;
        
        // Check for cross-tenant leakage
        self.isolation.validate_no_leakage(source_tenant_id, pii_data)?;
        
        Ok(())
    }

    /// Sanitize PII data for logging
    pub fn sanitize_pii_for_logging(
        &self,
        pii_data: &str,
        tenant_id: TenantId,
    ) -> String {
        self.isolation.sanitize_for_logging(pii_data, tenant_id)
    }

    /// Validate configuration isolation
    pub fn validate_config_isolation(
        &self,
        context: &TenantContext,
        config_tenant_id: TenantId,
    ) -> IsolationResult<()> {
        self.isolation.verify_config_access(context, config_tenant_id)
    }
}

/// Isolation metrics tracker
#[derive(Debug, Clone, Default)]
pub struct IsolationMetrics {
    /// Number of isolation violations detected
    pub violations: u64,
    /// Number of cross-tenant access attempts
    pub cross_tenant_attempts: u64,
    /// Number of data leak detections
    pub data_leaks: u64,
    /// Number of successful isolation checks
    pub successful_checks: u64,
}

impl IsolationMetrics {
    /// Record an isolation violation
    pub fn record_violation(&mut self) {
        self.violations += 1;
    }

    /// Record a cross-tenant access attempt
    pub fn record_cross_tenant_attempt(&mut self) {
        self.cross_tenant_attempts += 1;
    }

    /// Record a data leak detection
    pub fn record_data_leak(&mut self) {
        self.data_leaks += 1;
    }

    /// Record a successful isolation check
    pub fn record_successful_check(&mut self) {
        self.successful_checks += 1;
    }

    /// Get the total number of checks
    pub fn total_checks(&self) -> u64 {
        self.successful_checks + self.violations + self.cross_tenant_attempts + self.data_leaks
    }

    /// Get the violation rate
    pub fn violation_rate(&self) -> f64 {
        let total = self.total_checks();
        if total == 0 {
            0.0
        } else {
            self.violations as f64 / total as f64
        }
    }
}

/// Thread-safe isolation metrics storage
#[derive(Clone)]
pub struct IsolationMetricsStorage {
    metrics: Arc<RwLock<HashMap<TenantId, IsolationMetrics>>>,
}

impl IsolationMetricsStorage {
    /// Create a new metrics storage
    pub fn new() -> Self {
        IsolationMetricsStorage {
            metrics: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Record a violation for a tenant
    pub fn record_violation(&self, tenant_id: TenantId) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.entry(tenant_id).or_default().record_violation();
    }

    /// Record a cross-tenant attempt for a tenant
    pub fn record_cross_tenant_attempt(&self, tenant_id: TenantId) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.entry(tenant_id).or_default().record_cross_tenant_attempt();
    }

    /// Record a data leak for a tenant
    pub fn record_data_leak(&self, tenant_id: TenantId) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.entry(tenant_id).or_default().record_data_leak();
    }

    /// Record a successful check for a tenant
    pub fn record_successful_check(&self, tenant_id: TenantId) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.entry(tenant_id).or_default().record_successful_check();
    }

    /// Get metrics for a tenant
    pub fn get_metrics(&self, tenant_id: TenantId) -> Option<IsolationMetrics> {
        let metrics = self.metrics.read().unwrap();
        metrics.get(&tenant_id).cloned()
    }

    /// Get all metrics
    pub fn get_all_metrics(&self) -> HashMap<TenantId, IsolationMetrics> {
        let metrics = self.metrics.read().unwrap();
        metrics.clone()
    }

    /// Clear metrics for a tenant
    pub fn clear_metrics(&self, tenant_id: TenantId) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.remove(&tenant_id);
    }

    /// Clear all metrics
    pub fn clear_all(&self) {
        let mut metrics = self.metrics.write().unwrap();
        metrics.clear();
    }
}

impl Default for IsolationMetricsStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_tenant::types::TenantConfig;

    #[test]
    fn test_verify_data_access_same_tenant() {
        let isolation = TenantIsolation::default();
        let tenant_id = Uuid::new_v4();
        let context = TenantContext::new(tenant_id, TenantConfig::default());
        
        assert!(isolation.verify_data_access(&context, tenant_id).is_ok());
    }

    #[test]
    fn test_verify_data_access_cross_tenant_strict() {
        let isolation = TenantIsolation::new(true);
        let tenant_id = Uuid::new_v4();
        let other_tenant_id = Uuid::new_v4();
        let context = TenantContext::new(tenant_id, TenantConfig::default());
        
        assert!(isolation.verify_data_access(&context, other_tenant_id).is_err());
    }

    #[test]
    fn test_verify_data_access_cross_tenant_non_strict() {
        let isolation = TenantIsolation::new(false);
        let tenant_id = Uuid::new_v4();
        let other_tenant_id = Uuid::new_v4();
        let context = TenantContext::new(tenant_id, TenantConfig::default());
        
        // Should not error in non-strict mode
        assert!(isolation.verify_data_access(&context, other_tenant_id).is_ok());
    }

    #[test]
    fn test_scoped_key() {
        let isolation = TenantIsolation::default();
        let tenant_id = Uuid::new_v4();
        let key = "my_data";
        
        let scoped = isolation.scoped_key(tenant_id, key);
        assert!(scoped.starts_with(&format!("tenant:{}:", tenant_id)));
        assert!(scoped.ends_with(key));
    }

    #[test]
    fn test_extract_tenant_from_key() {
        let isolation = TenantIsolation::default();
        let tenant_id = Uuid::new_v4();
        let scoped = isolation.scoped_key(tenant_id, "my_data");
        
        let extracted = isolation.extract_tenant_from_key(&scoped);
        assert_eq!(extracted, Some(tenant_id));
    }

    #[test]
    fn test_sanitize_for_logging_strict() {
        let isolation = TenantIsolation::new(true);
        let tenant_id = Uuid::new_v4();
        let data = format!("Data for tenant {}", tenant_id);
        
        let sanitized = isolation.sanitize_for_logging(&data, tenant_id);
        assert!(!sanitized.contains(&tenant_id.to_string()));
        assert!(sanitized.contains("[TENANT_ID]"));
    }

    #[test]
    fn test_validate_no_leakage() {
        let isolation = TenantIsolation::default();
        let tenant_id = Uuid::new_v4();
        let other_tenant_id = Uuid::new_v4();
        
        isolation.set_storage_config(tenant_id, TenantStorageConfig::default()).unwrap();
        isolation.set_storage_config(other_tenant_id, TenantStorageConfig::default()).unwrap();
        
        let clean_data = "This is clean data";
        assert!(isolation.validate_no_leakage(tenant_id, clean_data).is_ok());
        
        let leaky_data = format!("Data with reference to {}", other_tenant_id);
        assert!(isolation.validate_no_leakage(tenant_id, &leaky_data).is_err());
    }

    #[test]
    fn test_isolation_metrics() {
        let mut metrics = IsolationMetrics::default();
        
        metrics.record_successful_check();
        metrics.record_successful_check();
        metrics.record_violation();
        
        assert_eq!(metrics.successful_checks, 2);
        assert_eq!(metrics.violations, 1);
        assert_eq!(metrics.total_checks(), 3);
        assert!((metrics.violation_rate() - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_isolation_metrics_storage() {
        let storage = IsolationMetricsStorage::new();
        let tenant_id = Uuid::new_v4();
        
        storage.record_successful_check(tenant_id);
        storage.record_violation(tenant_id);
        
        let metrics = storage.get_metrics(tenant_id);
        assert!(metrics.is_some());
        assert_eq!(metrics.unwrap().successful_checks, 1);
    }
}
