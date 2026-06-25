// Multi-tenant architecture module
// 
// This module provides comprehensive multi-tenancy support for the Privacy Orchestrator,
// including tenant isolation, data segregation, per-tenant configuration, and lifecycle management.

pub mod types;
pub mod context;
pub mod storage;
pub mod isolation;
pub mod routing;
pub mod config;
pub mod lifecycle;
pub mod metrics;
pub mod validation;
pub mod migration;
pub mod backup;
pub mod testing;

// Re-export commonly used types
pub use types::{
    TenantId, UserId, RoleId, Tenant, User, Role, RoleDefinition, Permission,
    TenantContext, TenantConfig, TenantStatus, TenantMetrics, IsolationLevel,
    TenantStorageConfig,
};

pub use context::{ContextManager, ContextStorage, RequestContext, TenantContextBuilder};
pub use storage::TenantStorage;
pub use isolation::{TenantIsolation, DataIsolationValidator, IsolationMetrics, IsolationMetricsStorage};
pub use routing::{TenantRouter, RoutingConfig, RoutingStrategy, RequestInfo, RequestInfoBuilder};
pub use config::{TenantConfigManager, GlobalConfigDefaults, ConfigValidator, ConfigDiff};
pub use lifecycle::{TenantLifecycleManager, LifecycleError};
pub use metrics::{TenantMetricsCollector, AggregatedMetrics, MetricsExporter, HistoricalMetrics};
pub use validation::{TenantValidator, UserValidator, RoleValidator, PermissionValidator, ValidationDetails};
pub use migration::{TenantMigrationManager, MigrationPlan, MigrationType, MigrationStatus, MigrationOptions};
pub use backup::{TenantBackupManager, TenantBackup, BackupMetadata, BackupStatus, BackupStats};
pub use testing::{TenantTestFixture, TestScenario, MockDataGenerator, TenantAssertions, PerformanceBenchmark, IntegrationTestHelper};
