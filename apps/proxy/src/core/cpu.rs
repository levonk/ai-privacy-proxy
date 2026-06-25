use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use tracing::{debug, info, warn};

/// CPU affinity configuration
#[derive(Debug, Clone)]
pub struct CPUAffinityConfig {
    /// Number of worker threads
    pub worker_threads: usize,
    
    /// Whether to pin threads to specific cores
    pub enable_affinity: bool,
    
    /// Core IDs to use (empty = all cores)
    pub core_ids: Vec<usize>,
}

impl Default for CPUAffinityConfig {
    fn default() -> Self {
        let num_cores = num_cpus::get();
        Self {
            worker_threads: num_cores,
            enable_affinity: false,
            core_ids: Vec::new(),
        }
    }
}

/// CPU affinity manager for optimizing CPU utilization
pub struct CPUAffinityManager {
    config: CPUAffinityConfig,
    active_threads: AtomicUsize,
}

impl CPUAffinityManager {
    /// Create a new CPU affinity manager
    pub fn new(config: CPUAffinityConfig) -> Self {
        info!("Creating CPU affinity manager with {} worker threads", config.worker_threads);
        Self {
            config,
            active_threads: AtomicUsize::new(0),
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(CPUAffinityConfig::default())
    }

    /// Get the number of available CPU cores
    pub fn num_cores() -> usize {
        num_cpus::get()
    }

    /// Get the number of physical CPU cores
    pub fn num_physical_cores() -> usize {
        num_cpus::get_physical()
    }

    /// Set CPU affinity for the current thread
    pub fn set_thread_affinity(&self, core_id: usize) -> Result<(), anyhow::Error> {
        if !self.config.enable_affinity {
            debug!("CPU affinity disabled, skipping");
            return Ok(());
        }

        #[cfg(target_os = "linux")]
        {
            use libc::{cpu_set_t, sched_setaffinity, sched_getaffinity, CPU_SETSIZE, pid_t};
            
            let mut cpuset: cpu_set_t = unsafe { std::mem::zeroed() };
            unsafe { CPU_SETSIZE(&mut cpuset) };
            
            unsafe { libc::CPU_SET(core_id, &mut cpuset) };
            
            let result = unsafe {
                sched_setaffinity(0 as pid_t, std::mem::size_of::<cpu_set_t>(), &cpuset)
            };
            
            if result != 0 {
                return Err(anyhow::anyhow!("Failed to set CPU affinity: {}", result));
            }
            
            debug!("Set thread affinity to core {}", core_id);
            Ok(())
        }

        #[cfg(not(target_os = "linux"))]
        {
            warn!("CPU affinity not supported on this platform");
            Ok(())
        }
    }

    /// Get current thread affinity
    pub fn get_thread_affinity(&self) -> Result<Vec<usize>, anyhow::Error> {
        #[cfg(target_os = "linux")]
        {
            use libc::{cpu_set_t, sched_getaffinity, CPU_SETSIZE, pid_t};
            
            let mut cpuset: cpu_set_t = unsafe { std::mem::zeroed() };
            unsafe { CPU_SETSIZE(&mut cpuset) };
            
            let result = unsafe {
                sched_getaffinity(0 as pid_t, std::mem::size_of::<cpu_set_t>(), &mut cpuset)
            };
            
            if result != 0 {
                return Err(anyhow::anyhow!("Failed to get CPU affinity: {}", result));
            }
            
            let mut cores = Vec::new();
            for i in 0..CPU_SETSIZE {
                if unsafe { libc::CPU_ISSET(i, &cpuset) } {
                    cores.push(i);
                }
            }
            
            debug!("Thread affinity: {:?}", cores);
            Ok(cores)
        }

        #[cfg(not(target_os = "linux"))]
        {
            warn!("CPU affinity not supported on this platform");
            Ok(vec![])
        }
    }

    /// Register an active thread
    pub fn register_thread(&self) {
        let count = self.active_threads.fetch_add(1, Ordering::SeqCst) + 1;
        debug!("Registered thread, active threads: {}", count);
    }

    /// Unregister an active thread
    pub fn unregister_thread(&self) {
        let count = self.active_threads.fetch_sub(1, Ordering::SeqCst) - 1;
        debug!("Unregistered thread, active threads: {}", count);
    }

    /// Get the number of active threads
    pub fn active_threads(&self) -> usize {
        self.active_threads.load(Ordering::SeqCst)
    }

    /// Get the configuration
    pub fn config(&self) -> &CPUAffinityConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: CPUAffinityConfig) {
        self.config = config;
    }
}

impl Default for CPUAffinityManager {
    fn default() -> Self {
        Self::with_default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_affinity_manager_creation() {
        let manager = CPUAffinityManager::with_default_config();
        assert!(manager.config.worker_threads > 0);
    }

    #[test]
    fn test_num_cores() {
        let cores = CPUAffinityManager::num_cores();
        assert!(cores > 0);
        println!("Available CPU cores: {}", cores);
    }

    #[test]
    fn test_num_physical_cores() {
        let cores = CPUAffinityManager::num_physical_cores();
        assert!(cores > 0);
        println!("Physical CPU cores: {}", cores);
    }

    #[test]
    fn test_thread_registration() {
        let manager = CPUAffinityManager::with_default_config();
        manager.register_thread();
        assert_eq!(manager.active_threads(), 1);
        manager.unregister_thread();
        assert_eq!(manager.active_threads(), 0);
    }

    #[test]
    fn test_set_config() {
        let mut manager = CPUAffinityManager::with_default_config();
        let mut config = CPUAffinityConfig::default();
        config.worker_threads = 4;
        manager.set_config(config);
        assert_eq!(manager.config.worker_threads, 4);
    }
}
