use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Log entry for aggregation
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    
    /// Log level
    pub level: LogLevel,
    
    /// Log message
    pub message: String,
    
    /// Log source (module, file, etc.)
    pub source: String,
    
    /// Additional context
    pub context: HashMap<String, String>,
}

/// Log level
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Log aggregation and analysis
pub struct LogAggregator {
    logs: Arc<Mutex<Vec<LogEntry>>>,
    log_counts: Arc<Mutex<HashMap<LogLevel, usize>>>,
    error_patterns: Arc<Mutex<HashMap<String, usize>>>,
}

impl LogAggregator {
    /// Create a new log aggregator
    pub fn new() -> Self {
        Self {
            logs: Arc::new(Mutex::new(Vec::new())),
            log_counts: Arc::new(Mutex::new(HashMap::new())),
            error_patterns: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Add a log entry
    pub fn add_log(&self, entry: LogEntry) {
        // Add to logs
        let mut logs = self.logs.lock().unwrap();
        logs.push(entry.clone());
        
        // Update counts
        let mut log_counts = self.log_counts.lock().unwrap();
        *log_counts.entry(entry.level.clone()).or_insert(0) += 1;
        
        // Track error patterns
        if entry.level == LogLevel::Error || entry.level == LogLevel::Warn {
            let pattern = self.extract_error_pattern(&entry.message);
            let mut error_patterns = self.error_patterns.lock().unwrap();
            *error_patterns.entry(pattern).or_insert(0) += 1;
        }
        
        // Keep only last 10000 logs
        if logs.len() > 10000 {
            logs.remove(0);
        }
    }

    /// Extract error pattern from message
    fn extract_error_pattern(&self, message: &str) -> String {
        // Simple pattern extraction - remove numbers and specific values
        let pattern = message
            .chars()
            .map(|c| if c.is_numeric() { 'X' } else { c })
            .collect::<String>();
        pattern
    }

    /// Get all logs
    pub fn get_all_logs(&self) -> Vec<LogEntry> {
        let logs = self.logs.lock().unwrap();
        logs.clone()
    }

    /// Get logs by level
    pub fn get_logs_by_level(&self, level: LogLevel) -> Vec<LogEntry> {
        let logs = self.logs.lock().unwrap();
        logs
            .iter()
            .filter(|log| log.level == level)
            .cloned()
            .collect()
    }

    /// Get logs by source
    pub fn get_logs_by_source(&self, source: &str) -> Vec<LogEntry> {
        let logs = self.logs.lock().unwrap();
        logs
            .iter()
            .filter(|log| log.source == source)
            .cloned()
            .collect()
    }

    /// Get recent logs within a duration
    pub fn get_recent_logs(&self, duration: chrono::Duration) -> Vec<LogEntry> {
        let logs = self.logs.lock().unwrap();
        let cutoff = chrono::Utc::now() - duration;
        
        logs
            .iter()
            .filter(|log| log.timestamp > cutoff)
            .cloned()
            .collect()
    }

    /// Get log count by level
    pub fn get_log_count(&self, level: LogLevel) -> usize {
        let log_counts = self.log_counts.lock().unwrap();
        *log_counts.get(&level).unwrap_or(&0)
    }

    /// Get total log count
    pub fn get_total_log_count(&self) -> usize {
        let logs = self.logs.lock().unwrap();
        logs.len()
    }

    /// Get error patterns and their counts
    pub fn get_error_patterns(&self) -> HashMap<String, usize> {
        let error_patterns = self.error_patterns.lock().unwrap();
        error_patterns.clone()
    }

    /// Get most common error patterns
    pub fn get_common_error_patterns(&self, limit: usize) -> Vec<(String, usize)> {
        let error_patterns = self.error_patterns.lock().unwrap();
        let mut patterns: Vec<_> = error_patterns.iter().collect();
        patterns.sort_by(|a, b| b.1.cmp(a.1));
        patterns.truncate(limit);
        patterns.into_iter().map(|(k, v)| (k.clone(), *v)).collect()
    }

    /// Search logs by message content
    pub fn search_logs(&self, query: &str) -> Vec<LogEntry> {
        let logs = self.logs.lock().unwrap();
        logs
            .iter()
            .filter(|log| log.message.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect()
    }

    /// Get log statistics
    pub fn get_log_stats(&self) -> LogStats {
        let logs = self.logs.lock().unwrap();
        let log_counts = self.log_counts.lock().unwrap();
        
        let total = logs.len();
        let error = *log_counts.get(&LogLevel::Error).unwrap_or(&0);
        let warn = *log_counts.get(&LogLevel::Warn).unwrap_or(&0);
        let info = *log_counts.get(&LogLevel::Info).unwrap_or(&0);
        let debug = *log_counts.get(&LogLevel::Debug).unwrap_or(&0);
        let trace = *log_counts.get(&LogLevel::Trace).unwrap_or(&0);
        
        LogStats {
            total,
            error,
            warn,
            info,
            debug,
            trace,
        }
    }

    /// Clear old logs
    pub fn clear_old_logs(&self, duration: chrono::Duration) {
        let mut logs = self.logs.lock().unwrap();
        let cutoff = chrono::Utc::now() - duration;
        logs.retain(|log| log.timestamp > cutoff);
        
        // Rebuild counts
        let mut log_counts = self.log_counts.lock().unwrap();
        log_counts.clear();
        
        for log in logs.iter() {
            *log_counts.entry(log.level.clone()).or_insert(0) += 1;
        }
    }

    /// Clear all logs
    pub fn clear_all_logs(&self) {
        let mut logs = self.logs.lock().unwrap();
        logs.clear();
        
        let mut log_counts = self.log_counts.lock().unwrap();
        log_counts.clear();
        
        let mut error_patterns = self.error_patterns.lock().unwrap();
        error_patterns.clear();
    }
}

impl Default for LogAggregator {
    fn default() -> Self {
        Self::new()
    }
}

/// Log statistics
#[derive(Debug, Clone)]
pub struct LogStats {
    pub total: usize,
    pub error: usize,
    pub warn: usize,
    pub info: usize,
    pub debug: usize,
    pub trace: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_aggregator() {
        let aggregator = LogAggregator::new();
        
        let entry = LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Info,
            message: "Test message".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        };
        
        aggregator.add_log(entry);
        
        assert_eq!(aggregator.get_total_log_count(), 1);
    }

    #[test]
    fn test_logs_by_level() {
        let aggregator = LogAggregator::new();
        
        let entry1 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Error,
            message: "Error message".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        };
        
        let entry2 = LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Info,
            message: "Info message".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        };
        
        aggregator.add_log(entry1);
        aggregator.add_log(entry2);
        
        let errors = aggregator.get_logs_by_level(LogLevel::Error);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_search_logs() {
        let aggregator = LogAggregator::new();
        
        let entry = LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Info,
            message: "Test message with keyword".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        };
        
        aggregator.add_log(entry);
        
        let results = aggregator.search_logs("keyword");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_error_patterns() {
        let aggregator = LogAggregator::new();
        
        let entry = LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Error,
            message: "Error code 123 occurred".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        };
        
        aggregator.add_log(entry);
        
        let patterns = aggregator.get_error_patterns();
        assert_eq!(patterns.len(), 1);
    }

    #[test]
    fn test_log_stats() {
        let aggregator = LogAggregator::new();
        
        aggregator.add_log(LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Error,
            message: "Error".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        });
        
        aggregator.add_log(LogEntry {
            timestamp: chrono::Utc::now(),
            level: LogLevel::Info,
            message: "Info".to_string(),
            source: "test".to_string(),
            context: HashMap::new(),
        });
        
        let stats = aggregator.get_log_stats();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.error, 1);
        assert_eq!(stats.info, 1);
    }
}
