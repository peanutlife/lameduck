use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PolicyParseError {
    #[error("Failed to read policy file: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Failed to parse YAML: {0}")]
    YamlError(#[from] serde_yaml::Error),
    #[error("Invalid policy version: expected \"1.0\", got \"{0}\"")]
    InvalidVersion(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyFile {
    pub version: String,
    pub mode: PolicyMode,
    pub accounts: HashMap<String, AccountPolicy>,
    pub proxy: ProxyConfig,
    pub vault: VaultConfig,
    #[serde(default)]
    pub notifications: NotificationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PolicyMode {
    Strict,
    Balanced,
    Permissive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountPolicy {
    pub provider: String,
    pub allowed_scopes: Vec<String>,
    pub denied_scopes: Vec<String>,
    pub rules: Vec<PolicyRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub action: String,
    pub verdict: Verdict,
    #[serde(default)]
    pub rate_limit: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Verdict {
    Allow,
    Deny,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub host: String,
    pub port: u16,
    pub dashboard_port: u16,
    pub tls: bool,
    pub log_level: String,
    pub audit_log: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    pub encryption: String,
    pub key_derivation: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NotificationConfig {
    #[serde(default)]
    pub push: bool,
    #[serde(default)]
    pub alert_on: Vec<String>,
}

pub fn parse_policy_file(path: &Path) -> Result<PolicyFile, PolicyParseError> {
    let contents = std::fs::read_to_string(path)?;
    parse_policy_str(&contents)
}

pub fn parse_policy_str(yaml: &str) -> Result<PolicyFile, PolicyParseError> {
    let policy: PolicyFile = serde_yaml::from_str(yaml)?;
    validate_policy(&policy)?;
    Ok(policy)
}

fn validate_policy(policy: &PolicyFile) -> Result<(), PolicyParseError> {
    if policy.version != "1.0" {
        return Err(PolicyParseError::InvalidVersion(policy.version.clone()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_balanced_policy() {
        let yaml = include_str!("../../policies/balanced.yaml");
        let policy = parse_policy_str(yaml).unwrap();
        assert_eq!(policy.version, "1.0");
        assert_eq!(policy.mode, PolicyMode::Balanced);
        assert!(policy.accounts.contains_key("gmail"));
        assert!(policy.accounts.contains_key("drive"));
        assert!(policy.accounts.contains_key("calendar"));
    }

    #[test]
    fn parse_strict_policy() {
        let yaml = include_str!("../../policies/strict.yaml");
        let policy = parse_policy_str(yaml).unwrap();
        assert_eq!(policy.mode, PolicyMode::Strict);
    }

    #[test]
    fn parse_permissive_policy() {
        let yaml = include_str!("../../policies/permissive.yaml");
        let policy = parse_policy_str(yaml).unwrap();
        assert_eq!(policy.mode, PolicyMode::Permissive);
    }

    #[test]
    fn reject_invalid_version() {
        let yaml = r#"
version: "2.0"
mode: balanced
accounts: {}
proxy:
  host: 127.0.0.1
  port: 9147
  dashboard_port: 9148
  tls: false
  log_level: info
  audit_log: ~/.lameduck/audit.log
vault:
  encryption: AES-256-GCM
  key_derivation: argon2id
  path: ~/.lameduck/vault/
"#;
        let result = parse_policy_str(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn gmail_rules_present() {
        let yaml = include_str!("../../policies/balanced.yaml");
        let policy = parse_policy_str(yaml).unwrap();
        let gmail = &policy.accounts["gmail"];
        assert_eq!(gmail.provider, "google");
        assert!(gmail.allowed_scopes.contains(&"gmail.readonly".to_string()));
        assert!(gmail.denied_scopes.contains(&"gmail.delete".to_string()));

        let send_rule = gmail
            .rules
            .iter()
            .find(|r| r.action == "messages.send")
            .unwrap();
        assert_eq!(send_rule.verdict, Verdict::Allow);
        assert_eq!(send_rule.rate_limit, Some("20/hour".to_string()));

        let delete_rule = gmail
            .rules
            .iter()
            .find(|r| r.action == "messages.delete")
            .unwrap();
        assert_eq!(delete_rule.verdict, Verdict::Deny);
    }
}
