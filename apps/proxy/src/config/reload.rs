use crate::config::loader::ConfigLoader;
use crate::config::types::AppConfig;
use crate::config::{ConfigError, ConfigResult};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// Hot-reload manager for configuration files
pub struct HotReloadManager {
    config: Arc<RwLock<AppConfig>>,
    watch_paths: Vec<PathBuf>,
    poll_interval: Duration,
    debounce_delay: Duration,
    last_modified: Arc<RwLock<std::collections::HashMap<PathBuf, std::time::SystemTime>>>,
    last_check: Arc<RwLock<Instant>>,
    is_running: Arc<RwLock<bool>>,
}

impl HotReloadManager {
    /// Create a new hot-reload manager
    pub fn new(
        initial_config: AppConfig,
        watch_paths: Vec<PathBuf>,
        poll_interval_secs: u64,
        debounce_ms: u64,
    ) -> Self {
        let poll_interval = Duration::from_secs(poll_interval_secs);
        let debounce_delay = Duration::from_millis(debounce_ms);
        
        let mut last_modified_map = std::collections::HashMap::new();
        for path in &watch_paths {
            if let Ok(metadata) = std::fs::metadata(path) {
                if let Ok(modified) = metadata.modified() {
                    last_modified_map.insert(path.clone(), modified);
                }
            }
        }

        HotReloadManager {
            config: Arc::new(RwLock::new(initial_config)),
            watch_paths,
            poll_interval,
            debounce_delay,
            last_modified: Arc::new(RwLock::new(last_modified_map)),
            last_check: Arc::new(RwLock::new(Instant::now())),
            is_running: Arc::new(RwLock::new(false)),
        }
    }

    /// Get the current configuration
    pub async fn get_config(&self) -> AppConfig {
        self.config.read().await.clone()
    }

    /// Check for configuration changes and reload if necessary
    pub async fn check_and_reload(&self) -> ConfigResult<bool> {
        let mut reloaded = false;
        let mut last_modified = self.last_modified.write().await;

        for path in &self.watch_paths {
            if !path.exists() {
                warn!("Watch path does not exist: {}", path.display());
                continue;
            }

            if let Ok(metadata) = std::fs::metadata(path) {
                if let Ok(current_modified) = metadata.modified() {
                    let previous_modified = last_modified.get(path);

                    if let Some(prev) = previous_modified {
                        if current_modified != *prev {
                            debug!("Configuration file changed: {}", path.display());
                            
                            match ConfigLoader::load_from_file(path) {
                                Ok(new_config) => {
                                    // Validate the new configuration
                                    if let Err(e) = crate::config::validation::ConfigValidator::validate(&new_config) {
                                        error!("Invalid configuration: {}", e);
                                        continue;
                                    }

                                    // Update configuration
                                    let mut config = self.config.write().await;
                                    *config = new_config;
                                    drop(config);
                                    
                                    last_modified.insert(path.clone(), current_modified);
                                    info!("Configuration reloaded successfully from: {}", path.display());
                                    reloaded = true;
                                }
                                Err(e) => {
                                    error!("Failed to reload configuration: {}", e);
                                }
                            }
                        }
                    } else {
                        // First time seeing this file
                        last_modified.insert(path.clone(), current_modified);
                    }
                }
            }
        }

        Ok(reloaded)
    }

    /// Start the hot-reloop background task
    pub async fn start(&self) -> ConfigResult<()> {
        let mut is_running = self.is_running.write().await;
        if *is_running {
            return Err(ConfigError::HotReload("Hot-reload is already running".to_string()));
        }
        *is_running = true;
        drop(is_running);

        info!("Starting hot-reload with interval: {:?}", self.poll_interval);

        let config = self.config.clone();
        let watch_paths = self.watch_paths.clone();
        let poll_interval = self.poll_interval;
        let debounce_delay = self.debounce_delay;
        let last_modified = self.last_modified.clone();
        let last_check = self.last_check.clone();
        let is_running = self.is_running.clone();

        tokio::spawn(async move {
            let mut last_reload_time = Instant::now();

            loop {
                // Check if we should stop
                {
                    let running = is_running.read().await;
                    if !*running {
                        debug!("Hot-reloop stopped");
                        break;
                    }
                }

                // Check if enough time has passed since last check
                {
                    let mut last_check_guard = last_check.write().await;
                    if last_check_guard.elapsed() < poll_interval {
                        drop(last_check_guard);
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                    *last_check_guard = Instant::now();
                }

                // Check for changes
                let mut reloaded = false;
                let mut last_modified_guard = last_modified.write().await;

                for path in &watch_paths {
                    if !path.exists() {
                        continue;
                    }

                    if let Ok(metadata) = std::fs::metadata(path) {
                        if let Ok(current_modified) = metadata.modified() {
                            let previous_modified = last_modified_guard.get(path);

                            if let Some(prev) = previous_modified {
                                if current_modified != *prev {
                                    // Check debounce delay
                                    if last_reload_time.elapsed() >= debounce_delay {
                                        debug!("Configuration file changed: {}", path.display());
                                        
                                        match ConfigLoader::load_from_file(path) {
                                            Ok(new_config) => {
                                                if let Err(e) = crate::config::validation::ConfigValidator::validate(&new_config) {
                                                    error!("Invalid configuration: {}", e);
                                                    continue;
                                                }

                                                let mut config_guard = config.write().await;
                                                *config_guard = new_config;
                                                drop(config_guard);
                                                
                                                last_modified_guard.insert(path.clone(), current_modified);
                                                info!("Configuration reloaded successfully from: {}", path.display());
                                                reloaded = true;
                                                last_reload_time = Instant::now();
                                            }
                                            Err(e) => {
                                                error!("Failed to reload configuration: {}", e);
                                            }
                                        }
                                    }
                                }
                            } else {
                                last_modified_guard.insert(path.clone(), current_modified);
                            }
                        }
                    }
                }

                drop(last_modified_guard);

                if !reloaded {
                    tokio::time::sleep(poll_interval).await;
                }
            }
        });

        Ok(())
    }

    /// Stop the hot-reloop background task
    pub async fn stop(&self) {
        let mut is_running = self.is_running.write().await;
        *is_running = false;
        info!("Hot-reloop stop requested");
    }

    /// Manually trigger a configuration reload
    pub async fn reload(&self) -> ConfigResult<()> {
        let mut reloaded = false;
        let mut last_modified = self.last_modified.write().await;

        for path in &self.watch_paths {
            if !path.exists() {
                return Err(ConfigError::NotFound(path.to_string_lossy().to_string()));
            }

            match ConfigLoader::load_from_file(path) {
                Ok(new_config) => {
                    if let Err(e) = crate::config::validation::ConfigValidator::validate(&new_config) {
                        return Err(ConfigError::Validation(format!("Invalid configuration: {}", e)));
                    }

                    let mut config = self.config.write().await;
                    *config = new_config;
                    drop(config);
                    
                    if let Ok(metadata) = std::fs::metadata(path) {
                        if let Ok(modified) = metadata.modified() {
                            last_modified.insert(path.clone(), modified);
                        }
                    }
                    
                    reloaded = true;
                    info!("Configuration manually reloaded from: {}", path.display());
                }
                Err(e) => {
                    return Err(ConfigError::HotReload(format!("Failed to reload: {}", e)));
                }
            }
        }

        if !reloaded {
            return Err(ConfigError::HotReload("No configuration files were reloaded".to_string()));
        }

        Ok(())
    }

    /// Check if hot-reloop is currently running
    pub async fn is_running(&self) -> bool {
        *self.is_running.read().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[tokio::test]
    async fn test_hot_reload_manager_creation() {
        let config = AppConfig::default();
        let watch_paths = vec![PathBuf::from("/tmp/config.yaml")];
        
        let manager = HotReloadManager::new(config, watch_paths, 5, 1000);
        assert!(!manager.is_running().await);
    }

    #[tokio::test]
    async fn test_get_config() {
        let config = AppConfig::default();
        let watch_paths = vec![];
        let manager = HotReloadManager::new(config, watch_paths, 5, 1000);
        
        let retrieved = manager.get_config().await;
        assert_eq!(retrieved.server.host, "127.0.0.1");
    }

    #[tokio::test]
    async fn test_manual_reload() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let yaml_content = r#"
server:
  host: "test.local"
  port: 9999
  max_body_size: 10485760
  timeout_secs: 30
logging:
  level: "info"
  console: true
  file_path: null
  log_pii_content: false
transformation:
  pii_configs: {}
  default_mode: "REDACT_SAME_LENGTH"
confidence:
  min_confidence: 0.5
  high_confidence: 0.8
  pii_type_thresholds: {}
context:
  enabled: true
  context_window: 100
  sensitive_keywords: []
  safe_keywords: []
  pii_context_rules: {}
hot_reload:
  enabled: false
  poll_interval_secs: 5
  debounce_ms: 1000
  watch_paths: []
model_config_path: "config/model.yaml"
"#;
        temp_file.write_all(yaml_content.as_bytes()).unwrap();
        let yaml_path = temp_file.path().with_extension("yaml");
        std::fs::rename(temp_file.path(), &yaml_path).unwrap();
        
        let config = AppConfig::default();
        let watch_paths = vec![yaml_path.clone()];
        let manager = HotReloadManager::new(config, watch_paths, 5, 1000);
        
        let result = manager.reload().await;
        assert!(result.is_ok());
        
        let reloaded_config = manager.get_config().await;
        assert_eq!(reloaded_config.server.host, "test.local");
        assert_eq!(reloaded_config.server.port, 9999);
    }

    #[tokio::test]
    async fn test_manual_reload_invalid_file() {
        let config = AppConfig::default();
        let watch_paths = vec![PathBuf::from("/non/existent/file.yaml")];
        let manager = HotReloadManager::new(config, watch_paths, 5, 1000);
        
        let result = manager.reload().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_stop() {
        let config = AppConfig::default();
        let watch_paths = vec![];
        let manager = HotReloadManager::new(config, watch_paths, 5, 1000);
        
        manager.stop().await;
        assert!(!manager.is_running().await);
    }
}
