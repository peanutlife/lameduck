use anyhow::{bail, Result};

pub async fn authenticate(
    _client_id: &str,
    _client_secret: &str,
    _scope_names: &[String],
) -> Result<()> {
    bail!("GitHub OAuth is not yet implemented. Coming in a future release.")
}
