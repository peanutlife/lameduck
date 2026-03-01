use std::path::PathBuf;

use anyhow::{bail, Context, Result};

/// Find the OpenClaw configuration file.
pub fn find_config() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Cannot determine home directory")?;
    let config_path = home.join(".openclaw").join("config.json");

    if config_path.exists() {
        Ok(config_path)
    } else {
        bail!("OpenClaw config not found at {:?}", config_path)
    }
}

/// Patch the OpenClaw config to use the lameduck proxy.
pub fn patch_config(config_path: &std::path::Path, jwt_token: &str) -> Result<()> {
    let content = std::fs::read_to_string(config_path)?;
    let mut config: serde_json::Value = serde_json::from_str(&content)?;

    config["api_endpoint"] = serde_json::Value::String("http://localhost:9147".to_string());
    config["api_token"] = serde_json::Value::String(jwt_token.to_string());

    std::fs::write(config_path, serde_json::to_string_pretty(&config)?)?;

    Ok(())
}
