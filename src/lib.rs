//! SigmaOS system logger with comprehensive logging capabilities.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in logging.
#[derive(Debug, Error)]
pub enum LogError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid log entry: {0}")]
    InvalidEntry(String),
    #[error("Log file not found: {0}")]
    LogFileNotFound(String),
}

/// Log levels.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, PartialOrd)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl LogLevel {
    /// Returns the string representation.
    pub fn as_str(&self) -> &str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Fatal => "FATAL",
        }
    }

    /// Parses a log level from string.
    // Returns Option (not Result) and accepts aliases like "WARNING",
    // so the std FromStr trait does not fit.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "DEBUG" => Some(LogLevel::Debug),
            "INFO" => Some(LogLevel::Info),
            "WARN" | "WARNING" => Some(LogLevel::Warn),
            "ERROR" => Some(LogLevel::Error),
            "FATAL" => Some(LogLevel::Fatal),
            _ => None,
        }
    }
}

/// Log categories.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LogCategory {
    System,
    Kernel,
    User,
    Application,
    Security,
    Network,
    Hardware,
    Service,
    Custom(String),
}

impl LogCategory {
    /// Returns the string representation.
    pub fn as_str(&self) -> &str {
        match self {
            LogCategory::System => "system",
            LogCategory::Kernel => "kernel",
            LogCategory::User => "user",
            LogCategory::Application => "application",
            LogCategory::Security => "security",
            LogCategory::Network => "network",
            LogCategory::Hardware => "hardware",
            LogCategory::Service => "service",
            LogCategory::Custom(s) => s.as_str(),
        }
    }

    /// Parses a log category from string.
    // Returns Self (unknown names become Custom), so the std FromStr
    // trait does not fit.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "system" => LogCategory::System,
            "kernel" => LogCategory::Kernel,
            "user" => LogCategory::User,
            "application" => LogCategory::Application,
            "security" => LogCategory::Security,
            "network" => LogCategory::Network,
            "hardware" => LogCategory::Hardware,
            "service" => LogCategory::Service,
            _ => LogCategory::Custom(s.to_string()),
        }
    }
}

/// Log entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub category: LogCategory,
    pub source: String,
    pub message: String,
    pub metadata: HashMap<String, String>,
}

impl LogEntry {
    /// Creates a new log entry.
    pub fn new(level: LogLevel, category: LogCategory, source: String, message: String) -> Self {
        Self {
            id: format!("log-{}", Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            timestamp: Utc::now(),
            level,
            category,
            source,
            message,
            metadata: HashMap::new(),
        }
    }

    /// Adds metadata to the log entry.
    pub fn add_metadata(&mut self, key: String, value: String) {
        self.metadata.insert(key, value);
    }

    /// Gets metadata value.
    pub fn get_metadata(&self, key: &str) -> Option<&str> {
        self.metadata.get(key).map(|s| s.as_str())
    }

    /// Formats the log entry as a string.
    pub fn format(&self) -> String {
        format!(
            "[{}] [{}] [{}] {}: {}",
            self.timestamp.format("%Y-%m-%d %H:%M:%S%.3f UTC"),
            self.level.as_str(),
            self.category.as_str(),
            self.source,
            self.message
        )
    }
}

/// Log file configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogFileConfig {
    pub path: String,
    pub max_size_bytes: u64,
    pub max_files: usize,
    pub compress: bool,
    pub enabled: bool,
}

impl LogFileConfig {
    /// Creates a new log file configuration.
    pub fn new(path: String) -> Self {
        Self {
            path,
            max_size_bytes: 10 * 1024 * 1024, // 10MB
            max_files: 5,
            compress: true,
            enabled: true,
        }
    }

    /// Sets maximum file size.
    pub fn set_max_size(&mut self, size: u64) {
        self.max_size_bytes = size;
    }

    /// Sets maximum number of files.
    pub fn set_max_files(&mut self, count: usize) {
        self.max_files = count;
    }

    /// Enables compression.
    pub fn enable_compression(&mut self) {
        self.compress = true;
    }

    /// Disables compression.
    pub fn disable_compression(&mut self) {
        self.compress = false;
    }

    /// Enables the log file.
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Disables the log file.
    pub fn disable(&mut self) {
        self.enabled = false;
    }
}

/// Log configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    pub min_level: LogLevel,
    pub categories: Vec<LogCategory>,
    pub log_files: HashMap<String, LogFileConfig>,
    pub max_entries: usize,
    pub entries: Vec<LogEntry>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LogConfig {
    /// Creates a new log configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            min_level: LogLevel::Info,
            categories: vec![
                LogCategory::System,
                LogCategory::Kernel,
                LogCategory::User,
                LogCategory::Application,
                LogCategory::Security,
                LogCategory::Network,
                LogCategory::Hardware,
                LogCategory::Service,
            ],
            log_files: HashMap::new(),
            max_entries: 10000,
            entries: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets minimum log level.
    pub fn set_min_level(&mut self, level: LogLevel) {
        self.min_level = level;
        self.updated_at = Utc::now();
    }

    /// Adds a log category.
    pub fn add_category(&mut self, category: LogCategory) {
        if !self.categories.contains(&category) {
            self.categories.push(category);
            self.updated_at = Utc::now();
        }
    }

    /// Removes a log category.
    pub fn remove_category(&mut self, category: &LogCategory) {
        self.categories.retain(|c| c != category);
        self.updated_at = Utc::now();
    }

    /// Adds a log file configuration.
    pub fn add_log_file(&mut self, name: String, config: LogFileConfig) {
        self.log_files.insert(name, config);
        self.updated_at = Utc::now();
    }

    /// Removes a log file configuration.
    pub fn remove_log_file(&mut self, name: &str) {
        self.log_files.remove(name);
        self.updated_at = Utc::now();
    }

    /// Gets a log file configuration.
    pub fn get_log_file(&self, name: &str) -> Option<&LogFileConfig> {
        self.log_files.get(name)
    }

    /// Adds a log entry.
    pub fn add_entry(&mut self, entry: LogEntry) -> Result<(), LogError> {
        if entry.message.is_empty() {
            return Err(LogError::InvalidEntry("message cannot be empty".into()));
        }

        // Check if entry meets minimum level
        if entry.level < self.min_level {
            return Ok(());
        }

        // Check if category is enabled
        if !self.categories.contains(&entry.category) {
            return Ok(());
        }

        self.entries.push(entry);

        // Trim entries if exceeding max
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }

        self.updated_at = Utc::now();
        Ok(())
    }

    /// Lists all log entries.
    pub fn list_entries(&self) -> &[LogEntry] {
        &self.entries
    }

    /// Lists log entries by level.
    pub fn list_entries_by_level(&self, level: &LogLevel) -> Vec<&LogEntry> {
        self.entries.iter().filter(|e| &e.level == level).collect()
    }

    /// Lists log entries by category.
    pub fn list_entries_by_category(&self, category: &LogCategory) -> Vec<&LogEntry> {
        self.entries
            .iter()
            .filter(|e| &e.category == category)
            .collect()
    }

    /// Lists log entries by source.
    pub fn list_entries_by_source(&self, source: &str) -> Vec<&LogEntry> {
        self.entries.iter().filter(|e| e.source == source).collect()
    }

    /// Searches log entries by message content.
    pub fn search_entries(&self, query: &str) -> Vec<&LogEntry> {
        self.entries
            .iter()
            .filter(|e| e.message.contains(query))
            .collect()
    }

    /// Clears all log entries.
    pub fn clear_entries(&mut self) {
        self.entries.clear();
        self.updated_at = Utc::now();
    }

    /// Serializes to JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserializes from JSON.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// System logger for logging management.
pub struct SystemLogger {
    pub config: LogConfig,
    pub config_path: PathBuf,
}

impl SystemLogger {
    /// Creates a new system logger.
    pub fn new(config_path: PathBuf) -> Result<Self, LogError> {
        let config = if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            LogConfig::from_json(&content)?
        } else {
            LogConfig::new()
        };

        Ok(Self {
            config,
            config_path,
        })
    }

    /// Saves the current configuration.
    pub fn save(&self) -> Result<(), LogError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = self.config.to_json()?;
        fs::write(&self.config_path, json)?;
        Ok(())
    }

    /// Logs a message.
    pub fn log(
        &mut self,
        level: LogLevel,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        let entry = LogEntry::new(level, category, source, message);
        self.config.add_entry(entry)?;
        Ok(())
    }

    /// Logs a debug message.
    pub fn debug(
        &mut self,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        self.log(LogLevel::Debug, category, source, message)
    }

    /// Logs an info message.
    pub fn info(
        &mut self,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        self.log(LogLevel::Info, category, source, message)
    }

    /// Logs a warning message.
    pub fn warn(
        &mut self,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        self.log(LogLevel::Warn, category, source, message)
    }

    /// Logs an error message.
    pub fn error(
        &mut self,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        self.log(LogLevel::Error, category, source, message)
    }

    /// Logs a fatal message.
    pub fn fatal(
        &mut self,
        category: LogCategory,
        source: String,
        message: String,
    ) -> Result<(), LogError> {
        self.log(LogLevel::Fatal, category, source, message)
    }

    /// Lists all log entries.
    pub fn list_entries(&self) -> &[LogEntry] {
        self.config.list_entries()
    }

    /// Lists log entries by level.
    pub fn list_entries_by_level(&self, level: &LogLevel) -> Vec<&LogEntry> {
        self.config.list_entries_by_level(level)
    }

    /// Lists log entries by category.
    pub fn list_entries_by_category(&self, category: &LogCategory) -> Vec<&LogEntry> {
        self.config.list_entries_by_category(category)
    }

    /// Searches log entries.
    pub fn search_entries(&self, query: &str) -> Vec<&LogEntry> {
        self.config.search_entries(query)
    }

    /// Exports logs to a file.
    pub fn export_logs(&self, path: &str) -> Result<(), LogError> {
        let mut content = String::new();
        for entry in &self.config.entries {
            content.push_str(&entry.format());
            content.push('\n');
        }
        fs::write(path, content)?;
        Ok(())
    }

    /// Imports logs from a file.
    ///
    /// Lines matching `LogEntry::format()` output
    /// (`[ts] [LEVEL] [CATEGORY] source: message`) are parsed back into
    /// their original fields, including timestamp. Non-matching lines
    /// are imported verbatim as `Info`/`System` entries.
    pub fn import_logs(&mut self, path: &str) -> Result<usize, LogError> {
        let content = fs::read_to_string(path)?;
        let mut count = 0;
        for line in content.lines() {
            if line.is_empty() {
                continue;
            }
            let mut entry = match parse_log_line(line) {
                Some(parsed) => parsed,
                None => LogEntry::new(
                    LogLevel::Info,
                    LogCategory::System,
                    "import".to_string(),
                    line.to_string(),
                ),
            };
            entry.id = format!("import-{}", count);
            self.config.add_entry(entry)?;
            count += 1;
        }
        Ok(count)
    }
}

/// Parse a line produced by [`LogEntry::format`] back into a
/// [`LogEntry`]. Returns `None` for lines that do not match the
/// format.
fn parse_log_line(line: &str) -> Option<LogEntry> {
    // [YYYY-MM-DD HH:MM:SS.mmm UTC] [LEVEL] [CATEGORY] source: message
    let rest = line.strip_prefix('[')?;
    let (ts_str, rest) = rest.split_once("] [")?;
    let (level_str, rest) = rest.split_once("] [")?;
    let (cat_str, rest) = rest.split_once("] ")?;
    let (source, message) = rest.split_once(": ")?;

    let timestamp = DateTime::parse_from_str(ts_str, "%Y-%m-%d %H:%M:%S%.3f UTC")
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);

    let level = LogLevel::from_str(level_str)?;
    let category = LogCategory::from_str(cat_str);
    let mut entry = LogEntry::new(level, category, source.to_string(), message.to_string());
    entry.timestamp = timestamp;
    Some(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_log_level_parsing() {
        assert_eq!(LogLevel::from_str("DEBUG"), Some(LogLevel::Debug));
        assert_eq!(LogLevel::from_str("INFO"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("WARN"), Some(LogLevel::Warn));
        assert_eq!(LogLevel::from_str("ERROR"), Some(LogLevel::Error));
        assert_eq!(LogLevel::from_str("FATAL"), Some(LogLevel::Fatal));
        assert_eq!(LogLevel::from_str("INVALID"), None);
    }

    #[test]
    fn test_log_category_parsing() {
        assert_eq!(LogCategory::from_str("system"), LogCategory::System);
        assert_eq!(LogCategory::from_str("kernel"), LogCategory::Kernel);
        assert_eq!(
            LogCategory::from_str("custom"),
            LogCategory::Custom("custom".to_string())
        );
    }

    #[test]
    fn test_import_logs_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("logs.txt");

        // Build a file with one formatted line and one raw line.
        let entry = LogEntry::new(
            LogLevel::Warn,
            LogCategory::Kernel,
            "kmod".to_string(),
            "ring buffer wrap".to_string(),
        );
        let content = format!("{}\nraw unstructured line\n", entry.format());
        fs::write(&path, content).unwrap();

        let cfg_path = dir.path().join("logger.json");
        let mut logger = SystemLogger::new(cfg_path).unwrap();
        let n = logger.import_logs(path.to_str().unwrap()).unwrap();
        assert_eq!(n, 2);

        let entries = logger.list_entries();
        let parsed = entries
            .iter()
            .find(|e| e.source == "kmod")
            .expect("parsed entry missing");
        assert_eq!(parsed.level, LogLevel::Warn);
        assert_eq!(parsed.category, LogCategory::Kernel);
        assert_eq!(parsed.message, "ring buffer wrap");

        let raw = entries
            .iter()
            .find(|e| e.source == "import")
            .expect("raw entry missing");
        assert_eq!(raw.message, "raw unstructured line");
    }

    #[test]
    fn test_log_entry_creation() {
        let entry = LogEntry::new(
            LogLevel::Info,
            LogCategory::System,
            "test".to_string(),
            "Test message".to_string(),
        );
        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.category, LogCategory::System);
        assert_eq!(entry.source, "test");
        assert_eq!(entry.message, "Test message");
    }

    #[test]
    fn test_log_entry_format() {
        let entry = LogEntry::new(
            LogLevel::Error,
            LogCategory::Security,
            "auth".to_string(),
            "Authentication failed".to_string(),
        );
        let formatted = entry.format();
        assert!(formatted.contains("ERROR"));
        assert!(formatted.contains("security"));
        assert!(formatted.contains("auth"));
        assert!(formatted.contains("Authentication failed"));
    }

    #[test]
    fn test_log_config_creation() {
        let config = LogConfig::new();
        assert_eq!(config.min_level, LogLevel::Info);
        assert_eq!(config.categories.len(), 8);
        assert_eq!(config.entries.len(), 0);
    }

    #[test]
    fn test_add_log_entry() {
        let mut config = LogConfig::new();
        let entry = LogEntry::new(
            LogLevel::Info,
            LogCategory::System,
            "test".to_string(),
            "Test message".to_string(),
        );
        config.add_entry(entry).unwrap();
        assert_eq!(config.entries.len(), 1);
    }

    #[test]
    fn test_log_level_filtering() {
        let mut config = LogConfig::new();
        config.set_min_level(LogLevel::Warn);

        // Debug and Info should be filtered out
        let debug_entry = LogEntry::new(
            LogLevel::Debug,
            LogCategory::System,
            "test".to_string(),
            "Debug message".to_string(),
        );
        config.add_entry(debug_entry).unwrap();
        assert_eq!(config.entries.len(), 0);

        // Warn should be added
        let warn_entry = LogEntry::new(
            LogLevel::Warn,
            LogCategory::System,
            "test".to_string(),
            "Warning message".to_string(),
        );
        config.add_entry(warn_entry).unwrap();
        assert_eq!(config.entries.len(), 1);
    }

    #[test]
    fn test_category_filtering() {
        let mut config = LogConfig::new();
        config.remove_category(&LogCategory::Security);

        // Security category should be filtered out
        let security_entry = LogEntry::new(
            LogLevel::Info,
            LogCategory::Security,
            "test".to_string(),
            "Security message".to_string(),
        );
        config.add_entry(security_entry).unwrap();
        assert_eq!(config.entries.len(), 0);

        // System category should be added
        let system_entry = LogEntry::new(
            LogLevel::Info,
            LogCategory::System,
            "test".to_string(),
            "System message".to_string(),
        );
        config.add_entry(system_entry).unwrap();
        assert_eq!(config.entries.len(), 1);
    }

    #[test]
    fn test_list_entries_by_level() {
        let mut config = LogConfig::new();
        config
            .add_entry(LogEntry::new(
                LogLevel::Info,
                LogCategory::System,
                "test".to_string(),
                "Info".to_string(),
            ))
            .unwrap();
        config
            .add_entry(LogEntry::new(
                LogLevel::Error,
                LogCategory::System,
                "test".to_string(),
                "Error".to_string(),
            ))
            .unwrap();
        config
            .add_entry(LogEntry::new(
                LogLevel::Info,
                LogCategory::System,
                "test".to_string(),
                "Info2".to_string(),
            ))
            .unwrap();

        let info_entries = config.list_entries_by_level(&LogLevel::Info);
        assert_eq!(info_entries.len(), 2);

        let error_entries = config.list_entries_by_level(&LogLevel::Error);
        assert_eq!(error_entries.len(), 1);
    }

    #[test]
    fn test_search_entries() {
        let mut config = LogConfig::new();
        config
            .add_entry(LogEntry::new(
                LogLevel::Info,
                LogCategory::System,
                "test".to_string(),
                "Authentication failed".to_string(),
            ))
            .unwrap();
        config
            .add_entry(LogEntry::new(
                LogLevel::Info,
                LogCategory::System,
                "test".to_string(),
                "System started".to_string(),
            ))
            .unwrap();

        let results = config.search_entries("Authentication");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].message, "Authentication failed");
    }

    #[test]
    fn test_system_logger_creation() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logs.json");
        let logger = SystemLogger::new(config_path).unwrap();
        assert_eq!(logger.config.entries.len(), 0);
    }

    #[test]
    fn test_log_methods() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logs.json");
        let mut logger = SystemLogger::new(config_path).unwrap();

        // Set min level to Debug to capture all messages
        logger.config.set_min_level(LogLevel::Debug);

        logger
            .debug(
                LogCategory::System,
                "test".to_string(),
                "Debug message".to_string(),
            )
            .unwrap();
        logger
            .info(
                LogCategory::System,
                "test".to_string(),
                "Info message".to_string(),
            )
            .unwrap();
        logger
            .warn(
                LogCategory::System,
                "test".to_string(),
                "Warning message".to_string(),
            )
            .unwrap();
        logger
            .error(
                LogCategory::System,
                "test".to_string(),
                "Error message".to_string(),
            )
            .unwrap();
        logger
            .fatal(
                LogCategory::System,
                "test".to_string(),
                "Fatal message".to_string(),
            )
            .unwrap();

        assert_eq!(logger.list_entries().len(), 5);
    }

    #[test]
    fn test_export_import_logs() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logs.json");
        let export_path = temp_dir.path().join("exported.log");
        let mut logger = SystemLogger::new(config_path).unwrap();

        logger
            .info(
                LogCategory::System,
                "test".to_string(),
                "Test message".to_string(),
            )
            .unwrap();
        logger.export_logs(export_path.to_str().unwrap()).unwrap();

        // Create new logger and import
        let config_path2 = temp_dir.path().join("logs2.json");
        let mut logger2 = SystemLogger::new(config_path2).unwrap();
        let count = logger2.import_logs(export_path.to_str().unwrap()).unwrap();
        assert!(count > 0);
    }
}
