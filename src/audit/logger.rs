use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuditError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: String,
    pub agent_id: String,
    pub service: String,
    pub action: String,
    pub method: String,
    pub path: String,
    pub verdict: String,
    pub reason: String,
    pub latency_ms: u64,
    pub rate_limited: bool,
}

pub struct AuditLogger {
    log_path: PathBuf,
}

impl AuditLogger {
    pub fn new(log_path: &Path) -> Result<Self, AuditError> {
        if let Some(parent) = log_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Ok(Self {
            log_path: log_path.to_path_buf(),
        })
    }

    pub fn log(&self, entry: &AuditEntry) -> Result<(), AuditError> {
        let json = serde_json::to_string(entry)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        writeln!(file, "{}", json)?;

        tracing::info!(
            agent_id = %entry.agent_id,
            service = %entry.service,
            action = %entry.action,
            verdict = %entry.verdict,
            latency_ms = entry.latency_ms,
            "Policy decision"
        );

        Ok(())
    }

    pub fn read_entries(
        &self,
        limit: Option<usize>,
        blocked_only: bool,
    ) -> Result<Vec<AuditEntry>, AuditError> {
        if !self.log_path.exists() {
            return Ok(Vec::new());
        }

        let file = std::fs::File::open(&self.log_path)?;
        let reader = BufReader::new(file);

        let mut entries: Vec<AuditEntry> = Vec::new();
        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let entry: AuditEntry = serde_json::from_str(&line)?;
            if blocked_only && entry.verdict != "DENY" {
                continue;
            }
            entries.push(entry);
        }

        // Return the most recent entries
        if let Some(limit) = limit {
            let start = entries.len().saturating_sub(limit);
            entries = entries[start..].to_vec();
        }

        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_entry(verdict: &str) -> AuditEntry {
        AuditEntry {
            timestamp: "2026-03-01T12:00:00Z".to_string(),
            agent_id: "test-agent".to_string(),
            service: "gmail".to_string(),
            action: "messages.list".to_string(),
            method: "GET".to_string(),
            path: "/gmail/v1/users/me/messages".to_string(),
            verdict: verdict.to_string(),
            reason: "test reason".to_string(),
            latency_ms: 5,
            rate_limited: false,
        }
    }

    #[test]
    fn log_and_read_entries() {
        let tmp = TempDir::new().unwrap();
        let log_path = tmp.path().join("audit.log");
        let logger = AuditLogger::new(&log_path).unwrap();

        logger.log(&test_entry("ALLOW")).unwrap();
        logger.log(&test_entry("DENY")).unwrap();
        logger.log(&test_entry("ALLOW")).unwrap();

        let entries = logger.read_entries(None, false).unwrap();
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn read_blocked_only() {
        let tmp = TempDir::new().unwrap();
        let log_path = tmp.path().join("audit.log");
        let logger = AuditLogger::new(&log_path).unwrap();

        logger.log(&test_entry("ALLOW")).unwrap();
        logger.log(&test_entry("DENY")).unwrap();
        logger.log(&test_entry("ALLOW")).unwrap();

        let entries = logger.read_entries(None, true).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].verdict, "DENY");
    }

    #[test]
    fn read_with_limit() {
        let tmp = TempDir::new().unwrap();
        let log_path = tmp.path().join("audit.log");
        let logger = AuditLogger::new(&log_path).unwrap();

        for _ in 0..10 {
            logger.log(&test_entry("ALLOW")).unwrap();
        }

        let entries = logger.read_entries(Some(3), false).unwrap();
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn read_empty_log() {
        let tmp = TempDir::new().unwrap();
        let log_path = tmp.path().join("nonexistent.log");
        let logger = AuditLogger::new(&log_path).unwrap();

        let entries = logger.read_entries(None, false).unwrap();
        assert!(entries.is_empty());
    }

    #[test]
    fn entries_are_valid_json() {
        let tmp = TempDir::new().unwrap();
        let log_path = tmp.path().join("audit.log");
        let logger = AuditLogger::new(&log_path).unwrap();

        logger.log(&test_entry("ALLOW")).unwrap();

        let content = std::fs::read_to_string(&log_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(content.trim()).unwrap();
        assert_eq!(parsed["agent_id"], "test-agent");
        assert_eq!(parsed["verdict"], "ALLOW");
    }
}
