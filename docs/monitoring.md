# Monitoring & Observability

This document describes the monitoring and observability infrastructure for the Privacy Orchestrator service.

## Overview

The Privacy Orchestrator includes comprehensive monitoring capabilities for operational visibility, performance tracking, and alerting. The monitoring system is designed to provide insights into system health, PII operations, and business metrics without exposing sensitive information.

## Components

### 1. Structured Logging

**Location**: `src/monitoring/logging.rs`

The logging system provides comprehensive structured logging with the following features:

- **Multiple output formats**: Plain text and JSON for log aggregation
- **Configurable log levels**: trace, debug, info, warn, error
- **Structured fields**: All log entries include relevant context
- **PII-safe**: No sensitive data is logged by default

**Usage**:
```rust
use crate::monitoring::MonitoringLogger;

// Initialize comprehensive logging
MonitoringLogger::init_comprehensive_logging();

// Initialize JSON logging for aggregation
MonitoringLogger::init_json_logging();

// Log specific operations
MonitoringLogger::log_detection(100, 5, 0.95);
MonitoringLogger::log_transformation(100, 80, "redaction");
MonitoringLogger::log_proxy_request("POST", "/api/detect", 200, 50);
MonitoringLogger::log_error("ValidationError", "ERR001", "Invalid input format");
```

### 2. Metrics Collection

**Location**: `src/monitoring/metrics.rs`

Prometheus-compatible metrics collection with support for:

- **Counters**: Monotonically increasing values
- **Gauges**: Point-in-time values
- **Histograms**: Distribution observations
- **Performance timers**: Automatic duration tracking

**Usage**:
```rust
use crate::monitoring::{MetricsCollector, PerformanceTimer};

let collector = MetricsCollector::new();

// Counter metrics
collector.increment_counter("requests_total", 1.0);

// Gauge metrics
collector.set_gauge("active_connections", 10.0);

// Histogram observations
collector.observe_histogram("request_duration_ms", 25.5);

// Performance timing
let _timer = PerformanceTimer::start("detect_operation", Arc::new(collector));
// ... operation completes automatically
```

**Prometheus endpoint**: Metrics are available at `/metrics` in Prometheus format.

### 3. Distributed Tracing

**Location**: `src/monitoring/tracing.rs`

OpenTelemetry-style distributed tracing for end-to-end request tracking:

- **Span management**: Create parent/child span relationships
- **Context propagation**: Trace and span IDs
- **Event recording**: Add events to spans
- **Status tracking**: Track span success/failure
- **Export support**: JSON export for analysis

**Usage**:
```rust
use crate::monitoring::{TracingManager, ScopedSpan};

let manager = Arc::new(TracingManager::new());

// Manual span management
let context = manager.start_span("process_request", None);
manager.add_attribute(&context, "user_id", "12345");
manager.finish_span(&context);

// Scoped span (auto-finish)
let _span = ScopedSpan::new("process_request", manager.clone(), None);
_span.add_attribute("user_id", "12345");
// Auto-finishes when dropped
```

### 4. Health Checks

**Location**: `src/monitoring/health.rs`

Detailed health status monitoring with component-level checks:

- **Component health**: Individual component status tracking
- **Response times**: Component check latency
- **Overall status**: Aggregated system health
- **Health states**: Healthy, Degraded, Unhealthy

**Usage**:
```rust
use crate::monitoring::{HealthCheckManager, HealthState};

let mut manager = HealthCheckManager::new();
manager.register_component("model");

// Update component health
let mut details = HashMap::new();
details.insert("version".to_string(), "1.0.0".to_string());
manager.update_component_health("model", HealthState::Healthy, Some(10), details);

// Get overall health
let health = manager.get_health_status();
println!("System status: {:?}", health.status);
```

**Health endpoint**: Health status available at `/health`.

### 5. Alert System

**Location**: `src/monitoring/alerts.rs`

Threshold-based alerting with configurable conditions:

- **Alert conditions**: Greater than, less than, equal to, percentage change
- **Severity levels**: Info, Warning, Error, Critical
- **Cooldown periods**: Prevent alert fatigue
- **Alert statistics**: Track alert patterns

**Usage**:
```rust
use crate::monitoring::{AlertManager, AlertDefinition, AlertCondition, AlertSeverity};

let manager = AlertManager::new();

// Define an alert
let alert = AlertDefinition {
    name: "high_error_rate".to_string(),
    metric: "error_rate".to_string(),
    condition: AlertCondition::GreaterThan(0.1),
    severity: AlertSeverity::Critical,
    cooldown: Duration::from_secs(300),
    enabled: true,
};

manager.add_alert(alert);

// Update metric and check alerts
manager.update_metric("error_rate", 0.15);
```

### 6. Business Metrics

**Location**: `src/monitoring/business.rs`

PII-specific business metrics tracking:

- **Detection metrics**: Count by PII type
- **Transformation metrics**: Count by transformation type
- **Request metrics**: Count by endpoint
- **Error metrics**: Count by error type
- **Confidence tracking**: Average confidence scores

**Usage**:
```rust
use crate::monitoring::BusinessMetrics;

let metrics = BusinessMetrics::new();

// Record business events
metrics.record_detection("email", 5);
metrics.record_transformation("redaction", 10);
metrics.record_request("/api/detect");
metrics.record_error("ValidationError");
metrics.record_confidence(0.95);

// Get statistics
let avg_confidence = metrics.get_average_confidence();
```

### 7. Error Tracking

**Location**: `src/monitoring/errors.rs`

Error aggregation and analysis:

- **Error records**: Detailed error information
- **Error statistics**: Counts by type and severity
- **Pattern detection**: Identify common error patterns
- **Recent errors**: Time-based filtering

**Usage**:
```rust
use crate::monitoring::{ErrorTracker, ErrorRecord, ErrorSeverity};

let tracker = ErrorTracker::new();

// Record errors
tracker.record_simple_error("ValidationError", "ERR001", "Invalid input", ErrorSeverity::Medium);

// Get statistics
let stats = tracker.get_error_stats();
println!("Total errors: {}", stats.total);
```

### 8. Performance Monitoring

**Location**: `src/monitoring/performance.rs`

Operation performance tracking:

- **Operation statistics**: Count, duration, success rate
- **Slowest operations**: Identify bottlenecks
- **Reliability tracking**: Success/failure rates
- **Performance timers**: Automatic timing

**Usage**:
```rust
use crate::monitoring::PerformanceMetrics;

let metrics = PerformanceMetrics::new();

// Record operations
metrics.record_operation("detect", 25, true);
metrics.record_operation("transform", 30, true);

// Get statistics
let stats = metrics.get_operation_stats("detect").unwrap();
println!("Average duration: {}ms", stats.average_duration_ms());
```

### 9. Resource Monitoring

**Location**: `src/monitoring/resources.rs`

System resource tracking:

- **CPU usage**: CPU utilization percentage
- **Memory usage**: Memory utilization
- **Network I/O**: Bytes sent/received
- **Disk I/O**: Bytes read/written
- **Uptime tracking**: Service uptime

**Usage**:
```rust
use crate::monitoring::ResourceMetrics;

let metrics = ResourceMetrics::new();

// Collect sample
let sample = metrics.collect_sample();
println!("CPU usage: {}%", sample.cpu_usage_percent);

// Get averages
let avg_cpu = metrics.get_average_cpu_usage(Duration::from_secs(60));
```

### 10. Log Aggregation

**Location**: `src/monitoring/logs.rs`

Log collection and analysis:

- **Log entries**: Structured log storage
- **Level filtering**: Filter by log level
- **Search functionality**: Search log messages
- **Error patterns**: Track common error patterns
- **Statistics**: Log counts by level

**Usage**:
```rust
use crate::monitoring::{LogAggregator, LogEntry, LogLevel};

let aggregator = LogAggregator::new();

// Add log entry
let entry = LogEntry {
    timestamp: chrono::Utc::now(),
    level: LogLevel::Info,
    message: "Request processed".to_string(),
    source: "proxy".to_string(),
    context: HashMap::new(),
};

aggregator.add_log(entry);

// Search logs
let results = aggregator.search_logs("error");
```

### 11. Dashboard Integration

**Location**: `src/monitoring/dashboard.rs`

Grafana/Prometheus dashboard configuration:

- **Prometheus config**: Scrape configuration
- **Grafana dashboards**: Pre-built dashboard JSON
- **Alert rules**: Prometheus alert rules
- **Docker Compose**: Complete monitoring stack

**Usage**:
```rust
use crate::monitoring::DashboardIntegration;

let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");

// Generate configurations
let prometheus_config = integration.generate_prometheus_config("privacy_orchestrator", "15s");
let grafana_dashboard = integration.generate_grafana_dashboard("Privacy Orchestrator");
let alert_rules = integration.generate_alert_rules();
let docker_compose = integration.generate_docker_compose();
```

### 12. Configuration

**Location**: `src/monitoring/config.rs`

Centralized monitoring configuration:

- **Logging config**: Log level, format, file output
- **Metrics config**: Endpoint, port, detailed metrics
- **Tracing config**: Sample rate, export settings
- **Health config**: Check interval, components
- **Alert config**: Default cooldown, alert definitions
- **Resource config**: Collection interval, sample limits

**Usage**:
```rust
use crate::monitoring::MonitoringConfig;

// Load from environment
let config = MonitoringConfig::from_env();

// Validate configuration
if let Err(e) = config.validate() {
    eprintln!("Invalid config: {}", e);
}
```

## Configuration

### Environment Variables

The monitoring system can be configured via environment variables:

```bash
# Logging
LOG_LEVEL=info
LOG_JSON_FORMAT=false

# Metrics
METRICS_ENABLED=true
METRICS_PORT=9090

# Tracing
TRACING_ENABLED=true
TRACING_SAMPLE_RATE=1.0

# Health
HEALTH_ENDPOINT=/health

# Alerts
ALERTS_ENABLED=true

# Resources
RESOURCE_MONITORING_ENABLED=true
```

### Configuration File

Monitoring can also be configured via TOML configuration:

```toml
[monitoring.logging]
level = "info"
json_format = false
include_timestamps = true
include_target = true

[monitoring.metrics]
enabled = true
endpoint = "/metrics"
port = 9090
detailed = true

[monitoring.tracing]
enabled = true
sample_rate = 1.0
max_span_age_seconds = 3600
export_traces = false

[monitoring.health]
endpoint = "/health"
check_interval_seconds = 30
components = ["model", "proxy", "detection", "transformation"]

[monitoring.alerts]
enabled = true
default_cooldown_seconds = 300

[monitoring.resources]
enabled = true
collection_interval_seconds = 10
max_samples = 1000
```

## Monitoring Stack

### Docker Compose Setup

The monitoring stack can be deployed using Docker Compose:

```bash
# Generate docker-compose.yml
cargo run --bin ai-privacy-proxy -- generate-monitoring-stack

# Start the stack
docker-compose -f docker-compose.monitoring.yml up -d
```

**Components**:
- **Prometheus**: Metrics collection and storage (port 9090)
- **Grafana**: Visualization dashboards (port 3000)
- **AlertManager**: Alert routing and management (port 9093)

### Prometheus Configuration

Prometheus is configured to scrape metrics from the Privacy Orchestrator:

```yaml
scrape_configs:
  - job_name: 'privacy_orchestrator'
    scrape_interval: 15s
    static_configs:
      - targets: ['localhost:9090']
    metrics_path: '/metrics'
```

### Grafana Dashboards

Pre-built Grafana dashboards include:

- **Request Rate**: Requests per second by endpoint
- **Error Rate**: Error rate tracking
- **Latency**: Request latency percentiles
- **PII Detection**: Detection rate by PII type
- **Transformation**: Transformation rate by type
- **System Resources**: CPU, memory, network usage

### Alert Rules

Pre-configured Prometheus alert rules:

- **HighErrorRate**: Error rate > 0.1 errors/sec for 5 minutes
- **HighLatency**: 95th percentile latency > 1000ms for 5 minutes
- **LowDetectionRate**: Detection rate < 0.01 detections/sec for 10 minutes

## Security Considerations

### PII Protection

The monitoring system is designed to avoid exposing sensitive information:

- **No PII in logs**: Logs contain only metadata and counts
- **Sanitized errors**: Error messages are sanitized
- **Aggregate metrics**: Metrics are aggregated, not raw data
- **Configurable masking**: Sensitive fields can be masked

### Access Control

- **Metrics endpoint**: Consider authentication for production
- **Health endpoint**: Publicly accessible for load balancers
- **Grafana**: Configure authentication and authorization
- **Prometheus**: Restrict access to sensitive metrics

## Best Practices

### 1. Log Levels

Use appropriate log levels:
- **Trace**: Detailed debugging information
- **Debug**: Development and troubleshooting
- **Info**: Normal operational events
- **Warn**: Warning conditions that don't stop operation
- **Error**: Error conditions that affect operation

### 2. Metric Naming

Follow Prometheus naming conventions:
- Use `snake_case` for metric names
- Include units in metric names (e.g., `duration_ms`, `bytes_total`)
- Use suffixes for metric types: `_total` for counters, `_gauge` for gauges

### 3. Alert Thresholds

Set appropriate alert thresholds:
- Start with conservative thresholds
- Adjust based on baseline metrics
- Use cooldown periods to prevent alert fatigue
- Test alerts before production deployment

### 4. Performance Impact

Minimize monitoring overhead:
- Use sampling for high-frequency metrics
- Batch metric updates where possible
- Monitor the monitoring system itself
- Adjust collection intervals based on load

## Troubleshooting

### Metrics Not Appearing

1. Check metrics endpoint is accessible: `curl http://localhost:9090/metrics`
2. Verify Prometheus is scraping: Check Prometheus targets
3. Check metric collection is enabled in configuration
4. Review logs for collection errors

### High Memory Usage

1. Reduce sample retention in resource monitoring
2. Adjust histogram bucket sizes
3. Increase log rotation frequency
4. Reduce tracing sample rate

### Alert Fatigue

1. Increase alert cooldown periods
2. Adjust alert thresholds based on baselines
3. Use alert grouping in AlertManager
4. Implement alert suppression for maintenance windows

## Testing

The monitoring system includes comprehensive unit tests:

```bash
# Run monitoring tests
cargo test --lib monitoring

# Run specific test module
cargo test --lib monitoring::metrics
```

## Future Enhancements

Potential future improvements:

- **Custom metrics**: User-defined metric types
- **Dynamic alerting**: Machine learning-based anomaly detection
- **Log forwarding**: Integration with external log aggregators
- **Trace export**: OpenTelemetry protocol support
- **Advanced dashboards**: More sophisticated Grafana dashboards
- **Metric retention**: Long-term metric storage strategies
