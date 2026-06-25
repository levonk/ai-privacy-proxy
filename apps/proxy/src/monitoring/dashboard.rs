

/// Dashboard integration for Grafana/Prometheus
pub struct DashboardIntegration {
    prometheus_url: String,
    grafana_url: String,
    api_key: Option<String>,
}

impl DashboardIntegration {
    /// Create a new dashboard integration
    pub fn new(prometheus_url: &str, grafana_url: &str) -> Self {
        Self {
            prometheus_url: prometheus_url.to_string(),
            grafana_url: grafana_url.to_string(),
            api_key: None,
        }
    }

    /// Set API key for authentication
    pub fn set_api_key(&mut self, api_key: &str) {
        self.api_key = Some(api_key.to_string());
    }

    /// Generate Prometheus configuration
    pub fn generate_prometheus_config(&self, job_name: &str, scrape_interval: &str) -> String {
        format!(
            r#"
scrape_configs:
  - job_name: '{}'
    scrape_interval: {}
    static_configs:
      - targets: ['localhost:9090']
    metrics_path: '/metrics'
"#,
            job_name, scrape_interval
        )
    }

    /// Generate Grafana dashboard JSON
    pub fn generate_grafana_dashboard(&self, dashboard_name: &str) -> String {
        let dashboard = serde_json::json!({
            "dashboard": {
                "title": dashboard_name,
                "panels": [
                    {
                        "title": "Request Rate",
                        "targets": [
                            {
                                "expr": "rate(requests_total[1m])"
                            }
                        ]
                    },
                    {
                        "title": "Error Rate",
                        "targets": [
                            {
                                "expr": "rate(errors_total[1m])"
                            }
                        ]
                    },
                    {
                        "title": "Latency",
                        "targets": [
                            {
                                "expr": "histogram_quantile(0.95, request_duration_ms)"
                            }
                        ]
                    },
                    {
                        "title": "PII Detection Rate",
                        "targets": [
                            {
                                "expr": "rate(detection_email_count[1m])"
                            }
                        ]
                    },
                    {
                        "title": "Transformation Rate",
                        "targets": [
                            {
                                "expr": "rate(transformation_redaction_count[1m])"
                            }
                        ]
                    }
                ]
            }
        });

        serde_json::to_string_pretty(&dashboard).unwrap_or_default()
    }

    /// Generate alert rules for Prometheus
    pub fn generate_alert_rules(&self) -> String {
        format!(
            r#"
groups:
  - name: privacy_orchestrator_alerts
    rules:
      - alert: HighErrorRate
        expr: rate(errors_total[5m]) > 0.1
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High error rate detected"
          description: "Error rate is {{ $value }} errors/second"

      - alert: HighLatency
        expr: histogram_quantile(0.95, request_duration_ms) > 1000
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "High latency detected"
          description: "95th percentile latency is {{ $value }}ms"

      - alert: LowDetectionRate
        expr: rate(detection_email_count[5m]) < 0.01
        for: 10m
        labels:
          severity: info
        annotations:
          summary: "Low detection rate"
          description: "PII detection rate is {{ $value }} detections/second"
"#
        )
    }

    /// Generate monitoring stack Docker Compose configuration
    pub fn generate_docker_compose(&self) -> String {
        format!(
            r#"
version: '3.8'

services:
  prometheus:
    image: prom/prometheus:latest
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - prometheus_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'

  grafana:
    image: grafana/grafana:latest
    ports:
      - "3000:3000"
    volumes:
      - grafana_data:/var/lib/grafana
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    depends_on:
      - prometheus

  alertmanager:
    image: prom/alertmanager:latest
    ports:
      - "9093:9093"
    volumes:
      - ./alertmanager.yml:/etc/alertmanager/alertmanager.yml

volumes:
  prometheus_data:
  grafana_data:
"#
        )
    }

    /// Get Prometheus URL
    pub fn prometheus_url(&self) -> &str {
        &self.prometheus_url
    }

    /// Get Grafana URL
    pub fn grafana_url(&self) -> &str {
        &self.grafana_url
    }
}

impl Default for DashboardIntegration {
    fn default() -> Self {
        Self::new("http://localhost:9090", "http://localhost:3000")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dashboard_integration() {
        let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        
        assert_eq!(integration.prometheus_url(), "http://localhost:9090");
        assert_eq!(integration.grafana_url(), "http://localhost:3000");
    }

    #[test]
    fn test_prometheus_config() {
        let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        let config = integration.generate_prometheus_config("privacy_orchestrator", "15s");
        
        assert!(config.contains("privacy_orchestrator"));
        assert!(config.contains("15s"));
    }

    #[test]
    fn test_grafana_dashboard() {
        let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        let dashboard = integration.generate_grafana_dashboard("Privacy Orchestrator");
        
        assert!(dashboard.contains("Privacy Orchestrator"));
    }

    #[test]
    fn test_alert_rules() {
        let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        let rules = integration.generate_alert_rules();
        
        assert!(rules.contains("HighErrorRate"));
        assert!(rules.contains("HighLatency"));
    }

    #[test]
    fn test_docker_compose() {
        let integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        let compose = integration.generate_docker_compose();
        
        assert!(compose.contains("prometheus"));
        assert!(compose.contains("grafana"));
        assert!(compose.contains("alertmanager"));
    }

    #[test]
    fn test_api_key() {
        let mut integration = DashboardIntegration::new("http://localhost:9090", "http://localhost:3000");
        integration.set_api_key("test_key");
        
        assert!(integration.api_key.is_some());
    }
}
