use std::io::Write;
use std::net::TcpListener;
use std::path::Path;

use anyhow::{bail, Context, Result};
use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, RedirectUrl, Scope,
    TokenResponse, TokenUrl,
};

use crate::oauth::scopes::{check_dangerous_scopes, resolve_google_scope_urls};
use crate::vault::store::TokenStore;
use crate::vault::StoredToken;

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

pub async fn authenticate(
    client_id: &str,
    client_secret: &str,
    scope_names: &[String],
    store: &TokenStore,
) -> Result<()> {
    // Warn about dangerous scopes
    let dangerous = check_dangerous_scopes(scope_names);
    if !dangerous.is_empty() {
        eprintln!(
            "WARNING: The following scopes are classified as dangerous: {:?}",
            dangerous
        );
        eprintln!("lameduck recommends using only safe scopes for AI agents.");
        eprint!("Continue anyway? (y/N): ");
        std::io::stderr().flush()?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if input.trim().to_lowercase() != "y" {
            bail!("OAuth authentication cancelled by user");
        }
    }

    // Resolve scope names to URLs
    let scope_urls = resolve_google_scope_urls(scope_names);
    if scope_urls.is_empty() {
        bail!(
            "No valid scopes found. Available: gmail.readonly, gmail.send, gmail.labels, \
             drive.readonly, drive.metadata, calendar.readonly"
        );
    }

    // Find an available port for the redirect
    let listener = TcpListener::bind("127.0.0.1:0").context("Failed to bind redirect listener")?;
    let port = listener.local_addr()?.port();
    let redirect_url = format!("http://127.0.0.1:{}", port);

    let client = BasicClient::new(
        ClientId::new(client_id.to_string()),
        Some(ClientSecret::new(client_secret.to_string())),
        AuthUrl::new(GOOGLE_AUTH_URL.to_string())?,
        Some(TokenUrl::new(GOOGLE_TOKEN_URL.to_string())?),
    )
    .set_redirect_uri(RedirectUrl::new(redirect_url)?);

    // Build authorization URL with reduced scopes
    let mut auth_request = client.authorize_url(CsrfToken::new_random);
    for scope_url in &scope_urls {
        auth_request = auth_request.add_scope(Scope::new(scope_url.clone()));
    }
    let (auth_url, csrf_token) = auth_request.url();

    // Open browser
    println!("Opening browser for Google OAuth consent...");
    println!("If the browser doesn't open, visit: {}", auth_url);
    if open::that(auth_url.as_str()).is_err() {
        eprintln!("Failed to open browser automatically.");
    }

    // Wait for the redirect callback
    println!("Waiting for OAuth callback on port {}...", port);
    let (code, state) = receive_callback(listener)?;

    // Verify CSRF token
    if state != *csrf_token.secret() {
        bail!("CSRF token mismatch — possible attack. Aborting.");
    }

    // Exchange code for tokens
    println!("Exchanging authorization code for tokens...");
    let token_result = client
        .exchange_code(AuthorizationCode::new(code))
        .request_async(oauth2::reqwest::async_http_client)
        .await
        .context("Failed to exchange authorization code")?;

    let access_token = token_result.access_token().secret().clone();
    let refresh_token = token_result.refresh_token().map(|t| t.secret().clone());

    // Determine which service this is for based on scopes
    let service = if scope_names.iter().any(|s| s.starts_with("gmail.")) {
        "gmail"
    } else if scope_names.iter().any(|s| s.starts_with("drive.")) {
        "drive"
    } else if scope_names.iter().any(|s| s.starts_with("calendar.")) {
        "calendar"
    } else {
        "google"
    };

    // Store in vault
    let stored = StoredToken {
        service: service.to_string(),
        provider: "google".to_string(),
        access_token,
        refresh_token,
        scopes: scope_names.to_vec(),
        created_at: chrono::Utc::now().to_rfc3339(),
        expires_at: token_result.expires_in().map(|d| {
            (chrono::Utc::now() + chrono::Duration::seconds(d.as_secs() as i64)).to_rfc3339()
        }),
    };

    store.store_token(&stored)?;
    println!("Token stored securely in vault for service: {}", service);
    println!("Scopes granted: {}", scope_names.join(", "));

    Ok(())
}

fn receive_callback(listener: TcpListener) -> Result<(String, String)> {
    let (mut stream, _) = listener
        .accept()
        .context("Failed to accept OAuth callback")?;

    let mut buf = [0u8; 4096];
    let n = std::io::Read::read(&mut stream, &mut buf)?;
    let request = String::from_utf8_lossy(&buf[..n]);

    // Parse the GET request for code and state parameters
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("");

    let query = path.split('?').nth(1).unwrap_or("");
    let params: std::collections::HashMap<String, String> = query
        .split('&')
        .filter_map(|pair| {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next()?.to_string();
            let value = parts.next()?.to_string();
            Some((key, value))
        })
        .collect();

    let code = params
        .get("code")
        .context("Missing 'code' in OAuth callback")?
        .clone();
    let state = params
        .get("state")
        .context("Missing 'state' in OAuth callback")?
        .clone();

    // Send a response to the browser
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n\
        <html><body><h2>Authentication successful!</h2>\
        <p>You can close this tab and return to the terminal.</p>\
        <script>window.close()</script></body></html>";
    std::io::Write::write_all(&mut stream, response.as_bytes())?;

    Ok((code, state))
}

/// Load OAuth client credentials from the lameduck config directory.
pub fn load_client_credentials(config_dir: &Path) -> Result<(String, String)> {
    let creds_path = config_dir.join("google_client.json");
    if !creds_path.exists() {
        bail!(
            "Google OAuth client credentials not found at {:?}\n\
             Create a Google Cloud project and download OAuth client credentials.\n\
             Save them to: {:?}",
            creds_path,
            creds_path
        );
    }

    let content = std::fs::read_to_string(&creds_path)?;
    let json: serde_json::Value = serde_json::from_str(&content)?;

    // Support both "installed" and "web" application types
    let creds = json
        .get("installed")
        .or_else(|| json.get("web"))
        .context("Invalid client credentials format")?;

    let client_id = creds["client_id"]
        .as_str()
        .context("Missing client_id")?
        .to_string();
    let client_secret = creds["client_secret"]
        .as_str()
        .context("Missing client_secret")?
        .to_string();

    Ok((client_id, client_secret))
}
