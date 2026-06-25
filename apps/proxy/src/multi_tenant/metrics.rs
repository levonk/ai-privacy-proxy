use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{TenantId, TenantMetrics};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::SystemTime;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during metrics operations
#[derive(Debug, Error)]
pub enum MetricsError {
    #[error("Metrics not found for tenant: {0}")]
    MetricsNotFound(TenantId),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Metrics aggregation error: {0}")]
    AggregationError(String),
}

/// Result type for metrics operations
pub type MetricsResult<T> = Result<T, MetricsError>;

/// Tenant metrics collector
pub struct TenantMetricsCollector {
    storage: TenantStorage,
    metrics: Arc<RwLock<HashMap<TenantId, TenantMetrics>>>,
}

impl TenantMetricsCollector {
    /// Create a new metrics collector
    pub fn new(storage: TenantStorage) -> Self {
        TenantMetricsCollector {
            storage,
            metrics: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Record an API request for a tenant
    pub fn record_api_request(&self, tenant_id: TenantId) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.api_requests += 1;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Record a PII detection for a tenant
    pub fn record_pii_detection(&self, tenant_id: TenantId) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.pii_detections += 1;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Record a transformation for a tenant
    pub fn record_transformation(&self, tenant_id: TenantId) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.transformations += 1;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Record bytes processed for a tenant
    pub fn record_bytes_processed(&self, tenant_id: TenantId, bytes: u64) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.bytes_processed += bytes;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Update active users count for a tenant
    pub fn update_active_users(&self, tenant_id: TenantId, count: u64) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.active_users = count;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Update storage usage for a tenant
    pub fn update_storage_usage(&self, tenant_id: TenantId, bytes: u64) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        tenant_metrics.storage_used_bytes = bytes;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Get metrics for a tenant
    pub fn get_metrics(&self, tenant_id: TenantId) -> MetricsResult<TenantMetrics> {
        let metrics = self.metrics.read()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        metrics.get(&tenant_id)
            .cloned()
            .ok_or(MetricsError::MetricsNotFound(tenant_id))
    }

    /// Get all metrics
    pub fn get_all_metrics(&self) -> MetricsResult<HashMap<TenantId, TenantMetrics>> {
        let metrics = self.metrics.read()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        Ok(metrics.clone())
    }

    /// Reset metrics for a tenant
    pub fn reset_metrics(&self, tenant_id: TenantId) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let tenant_metrics = metrics.entry(tenant_id).or_insert_with(|| {
            let mut m = TenantMetrics::default();
            m.tenant_id = tenant_id;
            m
        });
        
        *tenant_metrics = TenantMetrics::default();
        tenant_metrics.tenant_id = tenant_id;
        tenant_metrics.collected_at = SystemTime::now();
        
        Ok(())
    }

    /// Clear all metrics
    pub fn clear_all(&self) -> MetricsResult<()> {
        let mut metrics = self.metrics.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        metrics.clear();
        Ok(())
    }

    /// Aggregate metrics for all tenants
    pub fn aggregate_metrics(&self) -> MetricsResult<AggregatedMetrics> {
        let metrics = self.metrics.read()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let mut aggregated = AggregatedMetrics::default();
        
        for tenant_metrics in metrics.values() {
            aggregated.total_api_requests += tenant_metrics.api_requests;
            aggregated.total_pii_detections += tenant_metrics.pii_detections;
            aggregated.total_transformations += tenant_metrics.transformations;
            aggregated.total_bytes_processed += tenant_metrics.bytes_processed;
            aggregated.total_storage_used += tenant_metrics.storage_used_bytes;
            aggregated.total_active_users += tenant_metrics.active_users;
            aggregated.tenant_count += 1;
        }
        
        Ok(aggregated)
    }
}

/// Aggregated metrics across all tenants
#[derive(Debug, Clone, Default)]
pub struct AggregatedMetrics {
    /// Total API requests across all tenants
    pub total_api_requests: u64,
    
    /// Total PII detections across all tenants
    pub total_pii_detections: u64,
    
    /// Total transformations across all tenants
    pub total_transformations: u64,
    
    /// Total bytes processed across all tenants
    pub total_bytes_processed: u64,
    
    /// Total storage used across all tenants
    pub total_storage_used: u64,
    
    /// Total active users across all tenants
    pub total_active_users: u64,
    
    /// Number of tenants with metrics
    pub tenant_count: u64,
}

impl AggregatedMetrics {
    /// Get average API requests per tenant
    pub fn avg_api_requests_per_tenant(&self) -> f64 {
        if self.tenant_count == 0 {
            0.0
        } else {
            self.total_api_requests as f64 / self.tenant_count as f64
        }
    }

    /// Get average PII detections per tenant
    pub fn avg_pii_detections_per_tenant(&self) -> f64 {
        if self.tenant_count == 0 {
            0.0
        } else {
            self.total_pii_detections as f64 / self.tenant_count as f64
        }
    }

    /// Get average storage used per tenant
    pub fn avg_storage_per_tenant(&self) -> f64 {
        if self.tenant_count == 0 {
            0.0
        } else {
            self.total_storage_used as f64 / self.tenant_count as f64
        }
    }
}

/// Metrics exporter for Prometheus
pub struct MetricsExporter {
    collector: TenantMetricsCollector,
}

impl MetricsExporter {
    /// Create a new metrics exporter
    pub fn new(collector: TenantMetricsCollector) -> Self {
        MetricsExporter { collector }
    }

    /// Export metrics in Prometheus format
    pub fn export_prometheus(&self) -> MetricsResult<String> {
        let metrics = self.collector.get_all_metrics()?;
        let aggregated = self.collector.aggregate_metrics()?;
        
        let mut output = String::new();
        
        // Aggregated metrics
        output.push_str("# HELP privacy_orchestrator_total_api_requests Total API requests across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_api_requests counter\n");
        output.push_str(&format!("privacy_orchestrator_total_api_requests {}\n\n", aggregated.total_api_requests));
        
        output.push_str("# HELP privacy_orchestrator_total_pii_detections Total PII detections across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_pii_detections counter\n");
        output.push_str(&format!("privacy_orchestrator_total_pii_detections {}\n\n", aggregated.total_pii_detections));
        
        output.push_str("# HELP privacy_orchestrator_total_transformations Total transformations across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_transformations counter\n");
        output.push_str(&format!("privacy_orchestrator_total_transformations {}\n\n", aggregated.total_transformations));
        
        output.push_str("# HELP privacy_orchestrator_total_bytes_processed Total bytes processed across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_bytes_processed counter\n");
        output.push_str(&format!("privacy_orchestrator_total_bytes_processed {}\n\n", aggregated.total_bytes_processed));
        
        output.push_str("# HELP privacy_orchestrator_total_storage_used Total storage used across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_storage_used gauge\n");
        output.push_str(&format!("privacy_orchestrator_total_storage_used {}\n\n", aggregated.total_storage_used));
        
        output.push_str("# HELP privacy_orchestrator_total_active_users Total active users across all tenants\n");
        output.push_str("# TYPE privacy_orchestrator_total_active_users gauge\n");
        output.push_str(&format!("privacy_orchestrator_total_active_users {}\n\n", aggregated.total_active_users));
        
        output.push_str("# HELP privacy_orchestrator_tenant_count Number of tenants\n");
        output.push_str("# TYPE privacy_orchestrator_tenant_count gauge\n");
        output.push_str(&format!("privacy_orchestrator_tenant_count {}\n\n", aggregated.tenant_count));
        
        // Per-tenant metrics
        for (tenant_id, tenant_metrics) in metrics {
            let tenant_id_str = tenant_id.to_string().replace('-', "_");
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_api_requests API requests for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_api_requests counter\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_api_requests{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.api_requests));
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_pii_detections PII detections for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_pii_detections counter\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_pii_detections{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.pii_detections));
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_transformations Transformations for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_transformations counter\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_transformations{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.transformations));
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_bytes_processed Bytes processed for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_bytes_processed counter\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_bytes_processed{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.bytes_processed));
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_storage_used Storage used for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_storage_used gauge\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_storage_used{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.storage_used_bytes));
            
            output.push_str(&format!("# HELP privacy_orchestrator_tenant_active_users Active users for tenant {}\n", tenant_id));
            output.push_str(&format!("# TYPE privacy_orchestrator_tenant_active_users gauge\n"));
            output.push_str(&format!("privacy_orchestrator_tenant_active_users{{tenant_id=\"{}\"}} {}\n\n", tenant_id_str, tenant_metrics.active_users));
        }
        
        Ok(output)
    }
}

/// Metrics snapshot for historical tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    /// Tenant ID
    pub tenant_id: TenantId,
    
    /// Snapshot timestamp
    pub timestamp: SystemTime,
    
    /// Metrics at this point in time
    pub metrics: TenantMetrics,
}

/// Historical metrics tracker
pub struct HistoricalMetrics {
    snapshots: Arc<RwLock<Vec<MetricsSnapshot>>>,
    max_snapshots: usize,
}

impl HistoricalMetrics {
    /// Create a new historical metrics tracker
    pub fn new(max_snapshots: usize) -> Self {
        HistoricalMetrics {
            snapshots: Arc::new(RwLock::new(Vec::new())),
            max_snapshots,
        }
    }

    /// Take a snapshot of current metrics
    pub fn take_snapshot(&self, tenant_id: TenantId, metrics: TenantMetrics) -> MetricsResult<()> {
        let mut snapshots = self.snapshots.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        let snapshot = MetricsSnapshot {
            tenant_id,
            timestamp: SystemTime::now(),
            metrics,
        };
        
        snapshots.push(snapshot);
        
        // Keep only the most recent snapshots
        if snapshots.len() > self.max_snapshots {
            snapshots.remove(0);
        }
        
        Ok(())
    }

    /// Get snapshots for a tenant
    pub fn get_tenant_snapshots(&self, tenant_id: TenantId) -> MetricsResult<Vec<MetricsSnapshot>> {
        let snapshots = self.snapshots.read()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        Ok(snapshots
            .iter()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// Get all snapshots
    pub fn get_all_snapshots(&self) -> MetricsResult<Vec<MetricsSnapshot>> {
        let snapshots = self.snapshots.read()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        Ok(snapshots.clone())
    }

    /// Clear all snapshots
    pub fn clear_all(&self) -> MetricsResult<()> {
        let mut snapshots = self.snapshots.write()
            .map_err(|e| MetricsError::AggregationError(e.to_string()))?;
        
        snapshots.clear();
        Ok(())
    }
}

impl Default for HistoricalMetrics {
    fn default() -> Self {
        Self::new(100) // Keep last 100 snapshots by default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_api_request() {
        let collector = TenantMetricsCollector::new(TenantStorage::new());
        let tenant_id = Uuid::new_v4();
        
        collector.record_api_request(tenant_id).unwrap();
        let metrics = collector.get_metrics(tenant_id).unwrap();
        
        assert_eq!(metrics.api_requests, 1);
    }

    #[test]
    fn test_record_multiple_metrics() {
        let collector = TenantMetricsCollector::new(TenantStorage::new());
        let tenant_id = Uuid::new_v4();
        
        collector.record_api_request(tenant_id).unwrap();
        collector.record_pii_detection(tenant_id).unwrap();
        collector.record_transformation(tenant_id).unwrap();
        collector.record_bytes_processed(tenant_id, 1024).unwrap();
        
        let metrics = collector.get_metrics(tenant_id).unwrap();
        
        assert_eq!(metrics.api_requests, 1);
        assert_eq!(metrics.pii_detections, 1);
        assert_eq!(metrics.transformations, 1);
        assert_eq!(metrics.bytes_processed, 1024);
    }

    #[test]
    fn test_aggregate_metrics() {
        let collector = TenantMetricsCollector::new(TenantStorage::new());
        let tenant_id1 = Uuid::new_v4();
        let tenant_id2 = Uuid::new_v4();
        
        collector.record_api_request(tenant_id1).unwrap();
        collector.record_api_request(tenant_id2).unwrap();
        collector.record_api_request(tenant_id2).unwrap();
        
        let aggregated = collector.aggregate_metrics().unwrap();
        
        assert_eq!(aggregated.total_api_requests, 3);
        assert_eq!(aggregated.tenant_count, 2);
    }

    #[test]
    fn test_reset_metrics() {
        let collector = TenantMetricsCollector::new(TenantStorage::new());
        let tenant_id = Uuid::new_v4();
        
        collector.record_api_request(tenant_id).unwrap();
        collector.reset_metrics(tenant_id).unwrap();
        
        let metrics = collector.get_metrics(tenant_id).unwrap();
        assert_eq!(metrics.api_requests, 0);
    }

    #[test]
    fn test_aggregated_metrics_averages() {
        let mut aggregated = AggregatedMetrics::default();
        aggregated.total_api_requests = 100;
        aggregated.tenant_count = 4;
        
        assert_eq!(aggregated.avg_api_requests_per_tenant(), 25.0);
    }

    #[test]
    fn test_historical_metrics() {
        let historical = HistoricalMetrics::new(10);
        let tenant_id = Uuid::new_v4();
        
        let mut metrics = TenantMetrics::default();
        metrics.api_requests = 10;
        
        historical.take_snapshot(tenant_id, metrics.clone()).unwrap();
        
        let snapshots = historical.get_tenant_snapshots(tenant_id).unwrap();
        assert_eq!(snapshots.len(), 1);
        assert_eq!(snapshots[0].metrics.api_requests, 10);
    }

    #[test]
    fn test_export_prometheus() {
        let collector = TenantMetricsCollector::new(TenantStorage::new());
        let tenant_id = Uuid::new_v4();
        
        collector.record_api_request(tenant_id).unwrap();
        
        let exporter = MetricsExporter::new(collector);
        let output = exporter.export_prometheus().unwrap();
        
        assert!(output.contains("privacy_orchestrator_total_api_requests"));
        assert!(output.contains("privacy_orchestrator_tenant_api_requests"));
    }
}
