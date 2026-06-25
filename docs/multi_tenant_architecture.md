# Multi-Tenant Architecture

## Overview

The Privacy Orchestrator supports multi-tenancy, allowing multiple organizations (tenants) to use the same service instance while maintaining complete data isolation and per-tenant configuration. This architecture is designed for commercial deployment where different companies or departments require separate privacy rules, data segregation, and configuration.

## Architecture Components

### Core Modules

The multi-tenant architecture is implemented in the `src/multi_tenant/` module with the following components:

#### 1. Types (`types.rs`)
Defines the core data structures for multi-tenancy:
- `Tenant`: Represents an organization/company
- `User`: Represents a user within a tenant
- `Role`: Defines user permissions (Admin, User, ReadOnly, Custom)
- `RoleDefinition`: Custom role with specific permissions
- `TenantContext`: Request-scoped tenant context
- `TenantConfig`: Per-tenant configuration
- `TenantMetrics`: Usage metrics per tenant
- `IsolationLevel`: Data isolation strategy (Strict, Schema, RowLevel)

#### 2. Storage (`storage.rs`)
In-memory storage for tenant data (can be replaced with database):
- CRUD operations for tenants, users, and roles
- Slug-based tenant lookup
- Email-based user lookup
- Per-tenant user and role lists

#### 3. Context (`context.rs`)
Manages tenant context during request processing:
- `ContextStorage`: Thread-safe context storage
- `ContextManager`: Manages tenant contexts
- `RequestContext`: Request-scoped context with metadata
- `TenantContextBuilder`: Builder pattern for context creation

#### 4. Isolation (`isolation.rs`)
Enforces tenant data isolation:
- `TenantIsolation`: Main isolation enforcer
- `DataIsolationValidator`: PII data isolation validation
- `IsolationMetrics`: Tracks isolation violations
- `IsolationMetricsStorage`: Thread-safe metrics storage

#### 5. Routing (`routing.rs`)
Routes requests to appropriate tenant contexts:
- `TenantRouter`: Routes requests based on strategy
- `RoutingStrategy`: Subdomain, Header, Path, Query, API Key
- `RoutingConfig`: Configuration for routing behavior
- `RequestInfo`: Request metadata for routing

#### 6. Configuration (`config.rs`)
Manages per-tenant configuration:
- `TenantConfigManager`: Manages tenant configurations
- `GlobalConfigDefaults`: Default configuration values
- `ConfigValidator`: Validates configuration values
- `ConfigDiff`: Tracks configuration changes

#### 7. Lifecycle (`lifecycle.rs`)
Manages tenant lifecycle operations:
- `TenantLifecycleManager`: Creates, suspends, deletes tenants
- State transitions: Active ↔ Suspended → PendingDeletion → Deleted
- User and role lifecycle management
- Storage usage tracking

#### 8. Metrics (`metrics.rs`)
Collects and reports tenant usage metrics:
- `TenantMetricsCollector`: Collects per-tenant metrics
- `AggregatedMetrics`: Cross-tenant metrics aggregation
- `MetricsExporter`: Prometheus format export
- `HistoricalMetrics`: Time-series metrics tracking

#### 9. Validation (`validation.rs`)
Validates tenant, user, and role data:
- `TenantValidator`: Validates tenant data
- `UserValidator`: Validates user data
- `RoleValidator`: Validates role definitions
- `PermissionValidator`: Validates permissions

#### 10. Migration (`migration.rs`)
Handles data migration between tenants:
- `TenantMigrationManager`: Manages migration operations
- `MigrationPlan`: Migration configuration
- `MigrationType`: Full, UsersOnly, ConfigOnly, Partial
- Rollback support for failed migrations

#### 11. Backup (`backup.rs`)
Provides backup and restore functionality:
- `TenantBackupManager`: Manages tenant backups
- `TenantBackup`: Complete tenant backup data
- `BackupMetadata`: Backup information
- Export/import backup data as JSON

#### 12. Testing (`testing.rs`)
Testing utilities for multi-tenant code:
- `TenantTestFixture`: Test fixture builder
- `TestScenario`: Complete test scenario
- `MockDataGenerator`: Mock data generation
- `TenantAssertions`: Test assertions
- `PerformanceBenchmark`: Performance measurement

## Tenant Isolation

### Isolation Levels

The architecture supports three isolation levels:

1. **Strict**: Complete isolation with separate databases per tenant
2. **Schema**: Schema-level isolation (same DB, separate schemas)
3. **RowLevel**: Row-level isolation (same schema, tenant_id column)

### Data Isolation Guarantees

- **Data Segregation**: Tenant data is never mixed between tenants
- **Configuration Isolation**: Each tenant has independent configuration
- **Context Isolation**: Request context is strictly scoped to tenant
- **Logging Isolation**: Logs are sanitized to prevent cross-tenant data leakage

### Isolation Enforcement

The isolation system enforces:
- Cross-tenant access prevention (in strict mode)
- Data leak detection and prevention
- Configuration access validation
- Request context validation

## Tenant Lifecycle

### States

Tenants can be in the following states:
- **Active**: Fully operational
- **Suspended**: Temporarily disabled (can be reactivated)
- **PendingDeletion**: Marked for deletion (no active users)
- **Deleted**: Permanently removed

### Valid Transitions

```
Active ↔ Suspended
Active → PendingDeletion
Suspended → PendingDeletion
PendingDeletion → Deleted
```

### Lifecycle Operations

- **Create**: Initialize a new tenant with default configuration
- **Suspend**: Temporarily disable a tenant
- **Activate**: Reactivate a suspended tenant
- **Mark for Deletion**: Prepare tenant for deletion (requires no active users)
- **Delete**: Permanently remove tenant and all data

## Request Routing

### Routing Strategies

Requests can be routed to tenants using multiple strategies:

1. **Subdomain**: `tenant.example.com`
2. **Header**: `X-Tenant-ID: tenant-id`
3. **Path**: `/tenant/tenant-id/api/...`
4. **Query**: `?tenant=tenant-id`
5. **API Key**: `X-API-Key: api-key` (mapped to tenant)

### Routing Configuration

```rust
let config = RoutingConfig {
    primary_strategy: RoutingStrategy::Header,
    fallback_strategies: vec![RoutingStrategy::Subdomain, RoutingStrategy::Query],
    header_name: Some("X-Tenant-ID".to_string()),
    query_param: Some("tenant".to_string()),
    ..Default::default()
};
```

## Tenant Configuration

### Configuration Options

Each tenant can configure:
- **PII Detection**: Enable/disable PII detection
- **Transformation**: Enable/disable transformation
- **Confidence Thresholds**: Per-PII-type thresholds
- **Transformation Rules**: Custom transformation rules
- **Allowed/Blocked PII Types**: Filter specific PII types
- **Context Rules**: Custom context-aware rules
- **Logging**: Whether to log PII content (security risk)
- **Retention Policy**: Data retention period
- **TOON Format**: Enable/disable TOON output

### Configuration Management

```rust
let manager = TenantConfigManager::with_defaults(storage);

// Get configuration
let config = manager.get_config(tenant_id)?;

// Update configuration
manager.update_config(tenant_id, new_config)?;

// Reset to defaults
manager.reset_to_defaults(tenant_id)?;
```

## Metrics and Monitoring

### Per-Tenant Metrics

- API request count
- PII detection count
- Transformation count
- Bytes processed
- Storage usage
- Active users

### Aggregated Metrics

- Total requests across all tenants
- Total PII detections
- Total transformations
- Total storage used
- Average metrics per tenant

### Prometheus Export

Metrics can be exported in Prometheus format:

```rust
let exporter = MetricsExporter::new(collector);
let prometheus_output = exporter.export_prometheus()?;
```

## Backup and Restore

### Backup Operations

```rust
let manager = TenantBackupManager::new(storage);

// Create backup
let backup = manager.create_backup(tenant_id, Some("Description"), true)?;

// Restore backup
manager.restore_backup(backup_id, Some(target_tenant_id))?;

// Export backup
let json = manager.export_backup(backup_id)?;

// Import backup
manager.import_backup(&json)?;
```

### Backup Management

- List backups per tenant
- Delete old backups (by age)
- Get backup statistics
- Export/import for portability

## Data Migration

### Migration Types

- **Full**: Complete tenant migration (users, config, roles)
- **UsersOnly**: Migrate users only
- **ConfigOnly**: Migrate configuration only
- **Partial**: Custom migration with field mappings

### Migration Process

```rust
let manager = TenantMigrationManager::new(storage);

// Create migration plan
let plan = manager.create_migration_plan(
    source_tenant_id,
    destination_tenant_id,
    MigrationType::Full,
    None,
)?;

// Execute migration
manager.execute_migration(plan.id)?;

// Rollback if needed
manager.rollback_migration(plan.id)?;
```

## Testing

### Test Fixture

```rust
let mut fixture = TenantTestFixture::new();

// Create test tenant
let tenant = fixture.create_test_tenant("test");

// Create test scenario
let scenario = fixture.create_test_scenario("test");

// Cleanup
fixture.cleanup();
```

### Mock Data Generation

```rust
let tenant = MockDataGenerator::random_tenant();
let user = MockDataGenerator::random_user(tenant.id);
let role = MockDataGenerator::random_role(tenant.id);
```

### Assertions

```rust
TenantAssertions::assert_tenant_exists(&storage, tenant_id);
TenantAssertions::assert_tenant_user_count(&storage, tenant_id, 5);
TenantAssertions::assert_tenant_status(&storage, tenant_id, TenantStatus::Active);
```

## Security Considerations

### Data Isolation

- **Strict Mode**: Enforces complete isolation, prevents any cross-tenant access
- **Validation**: All data access is validated for tenant ownership
- **Logging**: Logs are sanitized to prevent cross-tenant data leakage

### Configuration Security

- **PII Logging**: Disabled by default, warns if enabled
- **Validation**: All configuration values are validated
- **Default Values**: Secure defaults for all settings

### Access Control

- **Role-Based Access**: Admin, User, ReadOnly, Custom roles
- **Permission System**: Granular permissions for operations
- **Context Validation**: Request context is validated for permissions

## Performance Considerations

### Caching

- **Configuration Cache**: Tenant configurations are cached
- **Context Storage**: In-memory context storage for fast access
- **Metrics Collection**: Efficient metrics aggregation

### Scalability

- **Isolation Levels**: Choose appropriate isolation level for scale
- **Storage**: In-memory storage can be replaced with database
- **Metrics**: Efficient collection and aggregation

## Best Practices

### Tenant Creation

1. Validate tenant slug (no reserved words, valid format)
2. Set appropriate storage quotas
3. Configure default settings
4. Create initial admin user
5. Set up custom roles if needed

### Configuration Management

1. Use configuration validation
2. Track configuration changes with ConfigDiff
3. Use secure defaults
4. Document custom configurations
5. Regularly review security settings

### Backup Strategy

1. Regular automated backups
2. Retention policy based on compliance
3. Test restore procedures
4. Export backups for offsite storage
5. Monitor backup sizes

### Migration Planning

1. Validate source data before migration
2. Create backup before migration
3. Test migration with non-production data
4. Plan rollback procedure
5. Monitor migration metrics

## Future Enhancements

### Database Integration

Replace in-memory storage with:
- PostgreSQL for production
- Connection pooling
- Transaction support
- Query optimization

### Advanced Features

- Tenant-specific rate limiting
- Per-tenant API keys
- Advanced audit logging
- Real-time collaboration
- Tenant templates

### Monitoring

- Advanced metrics dashboards
- Alerting on isolation violations
- Performance monitoring per tenant
- Capacity planning

## API Reference

See individual module documentation for detailed API reference:
- `types.rs`: Core data structures
- `storage.rs`: Storage operations
- `context.rs`: Context management
- `isolation.rs`: Isolation enforcement
- `routing.rs`: Request routing
- `config.rs`: Configuration management
- `lifecycle.rs`: Lifecycle operations
- `metrics.rs`: Metrics collection
- `validation.rs`: Data validation
- `migration.rs`: Data migration
- `backup.rs`: Backup and restore
- `testing.rs`: Testing utilities
