use crate::multi_tenant::config::TenantConfigManager;
use crate::multi_tenant::context::ContextManager;
use crate::multi_tenant::isolation::TenantIsolation;
use crate::multi_tenant::lifecycle::TenantLifecycleManager;
use crate::multi_tenant::metrics::TenantMetricsCollector;
use crate::multi_tenant::storage::TenantStorage;
use crate::multi_tenant::types::{
    Permission, Role, RoleDefinition, Tenant, TenantConfig, TenantId, TenantStatus, User, UserId,
};
use std::collections::HashMap;
use std::time::SystemTime;
use uuid::Uuid;

/// Test fixture builder for multi-tenant testing
pub struct TenantTestFixture {
    /// Tenant storage
    pub storage: TenantStorage,
    
    /// Context manager
    pub context_manager: ContextManager,
    
    /// Lifecycle manager
    pub lifecycle_manager: TenantLifecycleManager,
    
    /// Config manager
    pub config_manager: TenantConfigManager,
    
    /// Metrics collector
    pub metrics_collector: TenantMetricsCollector,
    
    /// Isolation enforcer
    pub isolation: TenantIsolation,
    
    /// Created tenants
    pub tenants: Vec<Tenant>,
    
    /// Created users
    pub users: Vec<User>,
    
    /// Created roles
    pub roles: Vec<RoleDefinition>,
}

impl TenantTestFixture {
    /// Create a new test fixture
    pub fn new() -> Self {
        let storage = TenantStorage::new();
        let context_manager = ContextManager::with_default_storage();
        let config_manager = TenantConfigManager::with_defaults(storage.clone());
        let lifecycle_manager = TenantLifecycleManager::new(storage.clone(), config_manager.clone());
        let metrics_collector = TenantMetricsCollector::new(storage.clone());
        let isolation = TenantIsolation::default();

        TenantTestFixture {
            storage,
            context_manager,
            lifecycle_manager,
            config_manager,
            metrics_collector,
            isolation,
            tenants: Vec::new(),
            users: Vec::new(),
            roles: Vec::new(),
        }
    }

    /// Create a test tenant
    pub fn create_test_tenant(&mut self, slug: &str) -> Tenant {
        let tenant = self
            .lifecycle_manager
            .create_tenant(
                format!("Test Tenant {}", slug),
                slug.to_string(),
                format!("admin@{}.com", slug),
                None,
            )
            .unwrap();

        self.tenants.push(tenant.clone());
        tenant
    }

    /// Create a test user
    pub fn create_test_user(&mut self, tenant_id: TenantId, email: &str) -> User {
        let user = self
            .lifecycle_manager
            .create_user(tenant_id, format!("Test User {}", email), email.to_string(), Role::User)
            .unwrap();

        self.users.push(user.clone());
        user
    }

    /// Create a test role
    pub fn create_test_role(
        &mut self,
        tenant_id: TenantId,
        name: &str,
        permissions: Vec<Permission>,
    ) -> RoleDefinition {
        let role = self
            .lifecycle_manager
            .create_role(tenant_id, name.to_string(), "Test role".to_string(), permissions)
            .unwrap();

        self.roles.push(role.clone());
        role
    }

    /// Create a complete test scenario with tenant, users, and roles
    pub fn create_test_scenario(&mut self, slug: &str) -> TestScenario {
        let tenant = self.create_test_tenant(slug);
        
        let admin_user = self.create_test_user(tenant.id, "admin@example.com");
        let regular_user = self.create_test_user(tenant.id, "user@example.com");
        
        let admin_role = self.create_test_role(
            tenant.id,
            "Admin",
            vec![
                Permission::Administer,
                Permission::Configure,
                Permission::ManageUsers,
            ],
        );
        
        let user_role = self.create_test_role(
            tenant.id,
            "User",
            vec![Permission::ReadPII, Permission::WritePII],
        );

        TestScenario {
            tenant,
            admin_user,
            regular_user,
            admin_role,
            user_role,
        }
    }

    /// Clean up all test data
    pub fn cleanup(&mut self) {
        // Delete all users
        for user in &self.users {
            let _ = self.storage.delete_user(user.id);
        }

        // Delete all roles
        for role in &self.roles {
            let _ = self.storage.delete_role(role.id);
        }

        // Delete all tenants
        for tenant in &self.tenants {
            let _ = self.storage.delete_tenant(tenant.id);
        }

        // Clear all managers
        let _ = self.context_manager.clear_all();
        let _ = self.metrics_collector.clear_all();
        let _ = self.isolation.clear_all();
        let _ = self.config_manager.clear_all_cache();

        // Clear vectors
        self.tenants.clear();
        self.users.clear();
        self.roles.clear();
    }
}

impl Default for TenantTestFixture {
    fn default() -> Self {
        Self::new()
    }
}

/// Test scenario with tenant, users, and roles
#[derive(Debug, Clone)]
pub struct TestScenario {
    /// The tenant
    pub tenant: Tenant,
    
    /// Admin user
    pub admin_user: User,
    
    /// Regular user
    pub regular_user: User,
    
    /// Admin role
    pub admin_role: RoleDefinition,
    
    /// User role
    pub user_role: RoleDefinition,
}

impl TestScenario {
    /// Get the tenant ID
    pub fn tenant_id(&self) -> TenantId {
        self.tenant.id
    }

    /// Get the admin user ID
    pub fn admin_user_id(&self) -> UserId {
        self.admin_user.id
    }

    /// Get the regular user ID
    pub fn regular_user_id(&self) -> UserId {
        self.regular_user.id
    }
}

/// Mock data generator for testing
pub struct MockDataGenerator;

impl MockDataGenerator {
    /// Generate a random tenant
    pub fn random_tenant() -> Tenant {
        let slug = format!("tenant-{}", Uuid::new_v4().to_string()[..8].to_string());
        
        Tenant {
            id: Uuid::new_v4(),
            name: format!("Random Tenant {}", slug),
            slug: slug.clone(),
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

    /// Generate a random user
    pub fn random_user(tenant_id: TenantId) -> User {
        let email = format!("user-{}@example.com", Uuid::new_v4().to_string()[..8].to_string());
        
        User {
            id: Uuid::new_v4(),
            tenant_id,
            name: format!("Random User {}", email),
            email: email.clone(),
            role: Role::User,
            active: true,
            created_at: SystemTime::now(),
            updated_at: SystemTime::now(),
            last_login_at: None,
            metadata: HashMap::new(),
        }
    }

    /// Generate a random role
    pub fn random_role(tenant_id: TenantId) -> RoleDefinition {
        RoleDefinition {
            id: Uuid::new_v4(),
            tenant_id,
            name: format!("Random Role {}", Uuid::new_v4().to_string()[..8].to_string()),
            description: "A random test role".to_string(),
            permissions: vec![Permission::ReadPII],
            created_at: SystemTime::now(),
        }
    }

    /// Generate random tenant configuration
    pub fn random_config() -> TenantConfig {
        let mut config = TenantConfig::default();
        config.pii_detection_enabled = true;
        config.transformation_enabled = true;
        config.log_pii_content = false;
        config
    }
}

/// Assertion helpers for multi-tenant testing
pub struct TenantAssertions;

impl TenantAssertions {
    /// Assert that a tenant exists
    pub fn assert_tenant_exists(storage: &TenantStorage, tenant_id: TenantId) {
        assert!(
            storage.get_tenant(tenant_id).is_ok(),
            "Tenant {} should exist",
            tenant_id
        );
    }

    /// Assert that a tenant does not exist
    pub fn assert_tenant_not_exists(storage: &TenantStorage, tenant_id: TenantId) {
        assert!(
            storage.get_tenant(tenant_id).is_err(),
            "Tenant {} should not exist",
            tenant_id
        );
    }

    /// Assert that a user exists
    pub fn assert_user_exists(storage: &TenantStorage, user_id: UserId) {
        assert!(
            storage.get_user(user_id).is_ok(),
            "User {} should exist",
            user_id
        );
    }

    /// Assert that a user does not exist
    pub fn assert_user_not_exists(storage: &TenantStorage, user_id: UserId) {
        assert!(
            storage.get_user(user_id).is_err(),
            "User {} should not exist",
            user_id
        );
    }

    /// Assert that a tenant has a specific number of users
    pub fn assert_tenant_user_count(
        storage: &TenantStorage,
        tenant_id: TenantId,
        expected_count: usize,
    ) {
        let users = storage.list_tenant_users(tenant_id).unwrap();
        assert_eq!(
            users.len(),
            expected_count,
            "Tenant {} should have {} users",
            tenant_id,
            expected_count
        );
    }

    /// Assert that a tenant has a specific status
    pub fn assert_tenant_status(
        storage: &TenantStorage,
        tenant_id: TenantId,
        expected_status: TenantStatus,
    ) {
        let tenant = storage.get_tenant(tenant_id).unwrap();
        assert_eq!(
            tenant.status,
            expected_status,
            "Tenant {} should have status {:?}",
            tenant_id,
            expected_status
        );
    }

    /// Assert that isolation is enforced
    pub fn assert_isolation_enforced(isolation: &TenantIsolation, tenant_id: TenantId) {
        let config = isolation.get_storage_config(tenant_id).unwrap();
        assert!(
            matches!(
                config.isolation_level,
                crate::multi_tenant::types::IsolationLevel::Strict
                    | crate::multi_tenant::types::IsolationLevel::Schema
            ),
            "Tenant {} should have isolation enforced",
            tenant_id
        );
    }
}

/// Performance benchmark utilities
pub struct PerformanceBenchmark {
    start_times: HashMap<String, std::time::Instant>,
}

impl PerformanceBenchmark {
    /// Create a new performance benchmark
    pub fn new() -> Self {
        PerformanceBenchmark {
            start_times: HashMap::new(),
        }
    }

    /// Start timing an operation
    pub fn start(&mut self, operation: &str) {
        self.start_times
            .insert(operation.to_string(), std::time::Instant::now());
    }

    /// Stop timing an operation and return the duration
    pub fn stop(&mut self, operation: &str) -> Option<std::time::Duration> {
        self.start_times
            .remove(operation)
            .map(|start| start.elapsed())
    }

    /// Measure the duration of a function
    pub fn measure<F, R>(&mut self, operation: &str, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        self.start(operation);
        let result = f();
        let duration = self.stop(operation).unwrap();
        tracing::info!("Operation '{}' took {:?}", operation, duration);
        result
    }
}

impl Default for PerformanceBenchmark {
    fn default() -> Self {
        Self::new()
    }
}

/// Integration test helper
pub struct IntegrationTestHelper {
    fixture: TenantTestFixture,
}

impl IntegrationTestHelper {
    /// Create a new integration test helper
    pub fn new() -> Self {
        IntegrationTestHelper {
            fixture: TenantTestFixture::new(),
        }
    }

    /// Get the test fixture
    pub fn fixture(&mut self) -> &mut TenantTestFixture {
        &mut self.fixture
    }

    /// Run a test with automatic cleanup
    pub fn run_test<F, R>(&mut self, test: F) -> R
    where
        F: FnOnce(&mut TenantTestFixture) -> R,
    {
        let result = test(&mut self.fixture);
        self.fixture.cleanup();
        result
    }
}

impl Default for IntegrationTestHelper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_test_fixture() {
        let mut fixture = TenantTestFixture::new();
        
        let tenant = fixture.create_test_tenant("test");
        assert_eq!(fixture.tenants.len(), 1);
        assert_eq!(tenant.slug, "test");
        
        fixture.cleanup();
        assert_eq!(fixture.tenants.len(), 0);
    }

    #[test]
    fn test_create_test_scenario() {
        let mut fixture = TenantTestFixture::new();
        
        let scenario = fixture.create_test_scenario("test");
        assert_eq!(scenario.tenant.slug, "test");
        assert_eq!(scenario.admin_user.email, "admin@example.com");
        assert_eq!(scenario.regular_user.email, "user@example.com");
        
        fixture.cleanup();
    }

    #[test]
    fn test_mock_data_generator() {
        let tenant = MockDataGenerator::random_tenant();
        assert!(!tenant.slug.is_empty());
        
        let user = MockDataGenerator::random_user(tenant.id);
        assert_eq!(user.tenant_id, tenant.id);
        
        let role = MockDataGenerator::random_role(tenant.id);
        assert_eq!(role.tenant_id, tenant.id);
    }

    #[test]
    fn test_tenant_assertions() {
        let storage = TenantStorage::new();
        let tenant = storage
            .create_tenant(MockDataGenerator::random_tenant())
            .unwrap();
        
        TenantAssertions::assert_tenant_exists(&storage, tenant.id);
        TenantAssertions::assert_tenant_user_count(&storage, tenant.id, 0);
        
        storage.delete_tenant(tenant.id).unwrap();
        TenantAssertions::assert_tenant_not_exists(&storage, tenant.id);
    }

    #[test]
    fn test_performance_benchmark() {
        let mut benchmark = PerformanceBenchmark::new();
        
        let result = benchmark.measure("test_operation", || {
            // Simulate some work
            std::thread::sleep(std::time::Duration::from_millis(10));
            42
        });
        
        assert_eq!(result, 42);
    }

    #[test]
    fn test_integration_test_helper() {
        let mut helper = IntegrationTestHelper::new();
        
        let result = helper.run_test(|fixture| {
            let tenant = fixture.create_test_tenant("test");
            tenant.id
        });
        
        // Cleanup should have happened automatically
        assert_ne!(result, Uuid::nil());
    }
}
