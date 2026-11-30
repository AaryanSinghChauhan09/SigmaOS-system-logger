//! SigmaOS system logger.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug)]
pub enum LogError { InvalidEntry(String), }
impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidEntry(e) => write!(f, "invalid entry: {e}"), }
    }
}
impl std::error::Error for LogError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry { pub timestamp: String, pub level: String, pub message: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig { pub max_entries: usize, pub entries: Vec<LogEntry> }

impl LogConfig {
    pub fn new() -> Self { Self { max_entries: 1000, entries: Vec::new() } }
    pub fn add_entry(&mut self, entry: LogEntry) -> Result<(), LogError> {
        if entry.message.is_empty() { return Err(LogError::InvalidEntry("message empty".into())); }
        self.entries.push(entry);
        if self.entries.len() > self.max_entries { self.entries.remove(0); }
        Ok(())
    }
    pub fn list_entries(&self) -> &[LogEntry] { &self.entries }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_entry() { let mut cfg = LogConfig::new(); cfg.add_entry(LogEntry { timestamp: "2024-01-01".to_string(), level: "INFO".to_string(), message: "test".to_string() }).unwrap(); assert_eq!(cfg.list_entries().len(), 1); } }
