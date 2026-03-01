use std::path::Path;

use anyhow::{Context, Result};

/// Patch a generic agent's JSON config to use the lameduck proxy.
pub fn patch_config(
    config_path: &Path,
    token_field: &str,
    endpoint_field: &str,
    jwt_token: &str,
) -> Result<()> {
    let content = std::fs::read_to_string(config_path)
        .context(format!("Failed to read config: {:?}", config_path))?;

    let mut config: serde_json::Value = serde_json::from_str(&content)?;

    config[endpoint_field] = serde_json::Value::String("http://localhost:9147".to_string());
    config[token_field] = serde_json::Value::String(jwt_token.to_string());

    std::fs::write(config_path, serde_json::to_string_pretty(&config)?)?;

    Ok(())
}
