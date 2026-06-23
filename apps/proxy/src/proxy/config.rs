use serde::{Deserialize, Serialize};

/// Proxy-specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    /// Upstream service URL
    pub upstream_url: String,
    /// Upstream service port
    pub upstream_port: u16,
    /// Connection timeout in seconds
    pub connection_timeout_secs: u64,
    /// Maximum number of concurrent connections
    pub max_connections: usize,
    /// Whether to enable connection pooling
    pub enable_pooling: bool,
    /// Maximum idle connections in pool
    pub max_idle_connections: usize,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            upstream_url: "http://localhost".to_string(),
            upstream_port: 8081,
            connection_timeout_secs: 30,
            max_connections: 100,
            enable_pooling: true,
            max_idle_connections: 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proxy_config_default() {
        let config = ProxyConfig::default();
        assert_eq!(config.upstream_url, "http://localhost");
        assert_eq!(config.upstream_port, 8081);
    }
}
