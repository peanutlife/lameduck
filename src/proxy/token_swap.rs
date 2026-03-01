use reqwest::Client;
use thiserror::Error;

use crate::proxy::router::ResolvedAction;
use crate::vault::TokenStore;

#[derive(Error, Debug)]
pub enum TokenSwapError {
    #[error("Token not found for service: {0}")]
    TokenNotFound(String),
    #[error("Upstream request failed: {0}")]
    UpstreamFailed(#[from] reqwest::Error),
    #[error("Vault error: {0}")]
    VaultError(#[from] crate::vault::store::StoreError),
    #[error("Unsupported service: {0}")]
    UnsupportedService(String),
}

pub struct TokenSwapper {
    http_client: Client,
}

impl Default for TokenSwapper {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenSwapper {
    #[allow(clippy::too_many_arguments)]
    pub fn new() -> Self {
        Self {
            http_client: Client::builder()
                .use_rustls_tls()
                .build()
                .expect("Failed to create HTTP client"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn forward_request(
        &self,
        store: &TokenStore,
        action: &ResolvedAction,
        method: &str,
        path: &str,
        query: Option<&str>,
        body: bytes::Bytes,
        content_type: Option<&str>,
    ) -> Result<(u16, Vec<(String, String)>, bytes::Bytes), TokenSwapError> {
        let token = store.get_token(&action.service)?;

        let upstream_base = match action.service.as_str() {
            "gmail" | "drive" | "calendar" => "https://www.googleapis.com",
            "slack" => "https://slack.com",
            "github" => "https://api.github.com",
            _ => return Err(TokenSwapError::UnsupportedService(action.service.clone())),
        };

        let mut upstream_url = format!("{}{}", upstream_base, path);
        if let Some(q) = query {
            upstream_url.push('?');
            upstream_url.push_str(q);
        }

        let reqwest_method =
            reqwest::Method::from_bytes(method.as_bytes()).unwrap_or(reqwest::Method::GET);

        let mut req = self
            .http_client
            .request(reqwest_method, &upstream_url)
            .bearer_auth(&token.access_token);

        if !body.is_empty() {
            req = req.body(body);
            if let Some(ct) = content_type {
                req = req.header("content-type", ct);
            }
        }

        let resp = req.send().await?;

        let status = resp.status().as_u16();
        let headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .filter(|(name, _)| {
                let n = name.as_str();
                // Strip sensitive upstream headers
                n != "x-goog-authenticated-user-email"
                    && n != "server"
                    && n != "alt-svc"
                    && n != "transfer-encoding"
            })
            .map(|(name, value)| {
                (
                    name.as_str().to_string(),
                    value.to_str().unwrap_or("").to_string(),
                )
            })
            .collect();

        let resp_body = resp.bytes().await?;

        Ok((status, headers, resp_body))
    }
}
