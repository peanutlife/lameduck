use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use lameduck::audit::AuditLogger;
use lameduck::jwt::{JwtManager, ProxyClaims};
use lameduck::oauth;
use lameduck::policy::parser::parse_policy_file;
use lameduck::policy::templates;
use lameduck::policy::PolicyEvaluator;
use lameduck::proxy::token_swap::TokenSwapper;
use lameduck::proxy::{run_server, AppState};
use lameduck::vault::keyring;
use lameduck::vault::store::TokenStore;

#[derive(Parser)]
#[command(name = "lameduck")]
#[command(about = "Intentionally crippled credentials for AI agents")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize lameduck (creates ~/.lameduck/ with defaults)
    Init,

    /// Start the proxy daemon
    Start {
        /// Policy template or file path
        #[arg(short, long, default_value = "balanced")]
        policy: String,
        /// Port to listen on
        #[arg(short = 'P', long, default_value_t = 9147)]
        port: u16,
    },

    /// Authenticate with a service (opens browser for OAuth)
    Auth {
        /// Service to authenticate (gmail, drive, calendar)
        service: String,
        /// Comma-separated scopes (e.g., readonly,send)
        #[arg(short, long)]
        scope: String,
    },

    /// Configure an agent to use the proxy
    ConfigureAgent {
        /// Agent type (openclaw, mcp, generic)
        agent: String,
        /// Path to agent config file (for generic agents)
        #[arg(short, long)]
        config: Option<PathBuf>,
        /// JSON field name for the token
        #[arg(long)]
        token_field: Option<String>,
        /// JSON field name for the API endpoint
        #[arg(long)]
        endpoint_field: Option<String>,
    },

    /// Show proxy status
    Status,

    /// View or edit policy
    Policy {
        #[command(subcommand)]
        action: PolicyAction,
    },

    /// View audit log
    Log {
        /// Show only blocked requests
        #[arg(long)]
        blocked_only: bool,
        /// Number of recent entries to show
        #[arg(long)]
        last: Option<usize>,
    },

    /// Generate a proxy JWT for an agent
    GenerateToken {
        /// Agent ID
        #[arg(short, long)]
        agent_id: String,
        /// Agent name
        #[arg(short = 'n', long)]
        agent_name: String,
        /// Comma-separated services (gmail,drive,calendar)
        #[arg(short, long)]
        services: String,
        /// Token validity in hours
        #[arg(short, long, default_value_t = 720)]
        ttl_hours: i64,
    },
}

#[derive(Subcommand)]
enum PolicyAction {
    /// Show current policy
    Show,
    /// Set a policy rule
    Set {
        /// Action path (e.g., gmail.messages.delete)
        action: String,
        /// Verdict (ALLOW or DENY)
        verdict: String,
        /// Rate limit (e.g., 20/hour)
        #[arg(long)]
        rate_limit: Option<String>,
    },
}

fn lameduck_dir() -> Result<PathBuf> {
    let dir = dirs::home_dir()
        .context("Cannot determine home directory")?
        .join(".lameduck");
    Ok(dir)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("lameduck=info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init => cmd_init().await,
        Commands::Start { policy, port } => cmd_start(&policy, port).await,
        Commands::Auth { service, scope } => cmd_auth(&service, &scope).await,
        Commands::ConfigureAgent {
            agent,
            config,
            token_field,
            endpoint_field,
        } => cmd_configure_agent(&agent, config, token_field, endpoint_field).await,
        Commands::Status => cmd_status().await,
        Commands::Policy { action } => cmd_policy(action).await,
        Commands::Log { blocked_only, last } => cmd_log(blocked_only, last).await,
        Commands::GenerateToken {
            agent_id,
            agent_name,
            services,
            ttl_hours,
        } => cmd_generate_token(&agent_id, &agent_name, &services, ttl_hours).await,
    }
}

async fn cmd_init() -> Result<()> {
    let dir = lameduck_dir()?;

    if dir.exists() {
        println!("~/.lameduck/ already exists.");
        println!("Re-initializing will preserve existing vault and tokens.");
    }

    // Create directory structure
    std::fs::create_dir_all(&dir)?;
    std::fs::create_dir_all(dir.join("vault"))?;

    // Generate master key
    let key_path = dir.join("master.key");
    if !key_path.exists() {
        let key = keyring::generate_master_key();
        let salt = keyring::generate_salt();

        // Store key + salt (in production, this should be passphrase-protected)
        let key_data = serde_json::json!({
            "key": hex::encode(key),
            "salt": hex::encode(salt),
            "warning": "This file contains your master encryption key. Keep it safe."
        });
        std::fs::write(&key_path, serde_json::to_string_pretty(&key_data)?)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600))?;
        }
        println!("Generated master encryption key: {:?}", key_path);
    } else {
        println!("Master key already exists, skipping.");
    }

    // Generate JWT secret
    let jwt_secret_path = dir.join("jwt.secret");
    if !jwt_secret_path.exists() {
        let secret = keyring::generate_master_key();
        std::fs::write(&jwt_secret_path, hex::encode(secret))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&jwt_secret_path, std::fs::Permissions::from_mode(0o600))?;
        }
        println!("Generated JWT secret: {:?}", jwt_secret_path);
    }

    // Copy default policy
    let policy_path = dir.join("policy.yaml");
    if !policy_path.exists() {
        std::fs::write(&policy_path, templates::balanced_policy())?;
        println!("Created default policy (balanced): {:?}", policy_path);
    } else {
        println!("Policy file already exists, skipping.");
    }

    // Set directory permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }

    println!();
    println!("lameduck initialized successfully!");
    println!();
    println!("Next steps:");
    println!("  1. Set up Google OAuth credentials:");
    println!("     Save your client credentials JSON to ~/.lameduck/google_client.json");
    println!("  2. Authenticate with a service:");
    println!("     lameduck auth gmail --scope readonly,send");
    println!("  3. Start the proxy:");
    println!("     lameduck start");

    Ok(())
}

async fn cmd_start(policy_name: &str, port: u16) -> Result<()> {
    let dir = lameduck_dir()?;
    if !dir.exists() {
        bail!("lameduck not initialized. Run `lameduck init` first.");
    }

    // Load master key
    let master_key = load_master_key(&dir)?;

    // Load policy
    let policy_path = dir.join("policy.yaml");
    let policy =
        if policy_name == "balanced" || policy_name == "strict" || policy_name == "permissive" {
            let yaml = match policy_name {
                "strict" => templates::strict_policy(),
                "balanced" => templates::balanced_policy(),
                "permissive" => templates::permissive_policy(),
                _ => unreachable!(),
            };
            lameduck::policy::parser::parse_policy_str(yaml)?
        } else if std::path::Path::new(policy_name).exists() {
            parse_policy_file(std::path::Path::new(policy_name))?
        } else if policy_path.exists() {
            parse_policy_file(&policy_path)?
        } else {
            lameduck::policy::parser::parse_policy_str(templates::balanced_policy())?
        };

    println!("Policy loaded: mode={:?}", policy.mode);

    // Initialize components
    let evaluator = PolicyEvaluator::new(policy);
    let token_store = TokenStore::new(&dir.join("vault"), master_key)?;
    let jwt_secret = load_jwt_secret(&dir)?;
    let jwt_manager = JwtManager::new(&jwt_secret);
    let audit_logger = AuditLogger::new(&dir.join("audit.log"))?;

    let state = AppState {
        evaluator: Arc::new(evaluator),
        token_store: Arc::new(token_store),
        jwt_manager: Arc::new(jwt_manager),
        audit_logger: Arc::new(audit_logger),
        swapper: Arc::new(TokenSwapper::new()),
    };

    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse()?;
    println!();
    println!("  lameduck proxy starting");
    println!("  Listening on: http://{}", addr);
    println!("  Policy mode:  balanced");
    println!("  Audit log:    ~/.lameduck/audit.log");
    println!();
    println!("  Press Ctrl+C to stop.");
    println!();

    run_server(state, addr).await
}

async fn cmd_auth(service: &str, scope: &str) -> Result<()> {
    let dir = lameduck_dir()?;
    if !dir.exists() {
        bail!("lameduck not initialized. Run `lameduck init` first.");
    }

    let scope_names: Vec<String> = scope
        .split(',')
        .map(|s| {
            let s = s.trim();
            // Allow shorthand: "readonly" -> "gmail.readonly" for gmail service
            if s.contains('.') {
                s.to_string()
            } else {
                format!("{}.{}", service, s)
            }
        })
        .collect();

    let master_key = load_master_key(&dir)?;
    let store = TokenStore::new(&dir.join("vault"), master_key)?;

    match service {
        "gmail" | "drive" | "calendar" => {
            let (client_id, client_secret) = oauth::google::load_client_credentials(&dir)?;
            oauth::google::authenticate(&client_id, &client_secret, &scope_names, &store).await
        }
        "slack" => oauth::slack::authenticate("", "", &scope_names).await,
        "github" => oauth::github::authenticate("", "", &scope_names).await,
        _ => bail!(
            "Unsupported service: {}. Supported: gmail, drive, calendar, slack, github",
            service
        ),
    }
}

async fn cmd_configure_agent(
    agent: &str,
    config: Option<PathBuf>,
    token_field: Option<String>,
    endpoint_field: Option<String>,
) -> Result<()> {
    let dir = lameduck_dir()?;
    if !dir.exists() {
        bail!("lameduck not initialized. Run `lameduck init` first.");
    }

    match agent {
        "openclaw" => {
            println!("Configuring OpenClaw agent...");
            println!("Looking for ~/.openclaw/config.json...");

            let openclaw_config = dirs::home_dir()
                .context("Cannot find home directory")?
                .join(".openclaw")
                .join("config.json");

            if !openclaw_config.exists() {
                bail!(
                    "OpenClaw config not found at {:?}. \
                     Is OpenClaw installed?",
                    openclaw_config
                );
            }

            // Generate a proxy JWT for the agent
            let jwt_secret = load_jwt_secret(&dir)?;
            let jwt_manager = JwtManager::new(&jwt_secret);
            let claims = ProxyClaims::new(
                "openclaw",
                "OpenClaw Agent",
                vec![
                    "gmail".to_string(),
                    "drive".to_string(),
                    "calendar".to_string(),
                ],
                720, // 30 days
            );
            let token = jwt_manager.generate(&claims)?;

            // Patch the config
            let content = std::fs::read_to_string(&openclaw_config)?;
            let mut config_json: serde_json::Value = serde_json::from_str(&content)?;

            config_json["api_endpoint"] =
                serde_json::Value::String("http://localhost:9147".to_string());
            config_json["api_token"] = serde_json::Value::String(token.clone());

            std::fs::write(
                &openclaw_config,
                serde_json::to_string_pretty(&config_json)?,
            )?;

            println!("OpenClaw configured to use lameduck proxy.");
            println!("  Endpoint: http://localhost:9147");
            println!("  JWT token generated (valid for 30 days)");
        }
        "generic" => {
            let config_path = config.context("--config is required for generic agents")?;
            let token_key = token_field.unwrap_or_else(|| "api_token".to_string());
            let endpoint_key = endpoint_field.unwrap_or_else(|| "api_endpoint".to_string());

            if !config_path.exists() {
                bail!("Config file not found: {:?}", config_path);
            }

            let jwt_secret = load_jwt_secret(&dir)?;
            let jwt_manager = JwtManager::new(&jwt_secret);
            let claims = ProxyClaims::new(
                "generic-agent",
                "Generic Agent",
                vec![
                    "gmail".to_string(),
                    "drive".to_string(),
                    "calendar".to_string(),
                ],
                720,
            );
            let token = jwt_manager.generate(&claims)?;

            let content = std::fs::read_to_string(&config_path)?;
            let mut config_json: serde_json::Value = serde_json::from_str(&content)?;

            config_json[&endpoint_key] =
                serde_json::Value::String("http://localhost:9147".to_string());
            config_json[&token_key] = serde_json::Value::String(token);

            std::fs::write(&config_path, serde_json::to_string_pretty(&config_json)?)?;

            println!("Agent config updated: {:?}", config_path);
            println!(
                "  Endpoint field '{}' set to http://localhost:9147",
                endpoint_key
            );
            println!(
                "  Token field '{}' set to proxy JWT (valid for 30 days)",
                token_key
            );
        }
        "mcp" => {
            println!("MCP server configuration:");
            println!("  Set your MCP server's API base URL to http://localhost:9147");
            println!("  Generate a JWT token with: lameduck generate-token --agent-id mcp-server --agent-name \"MCP Server\" --services gmail,drive");
        }
        _ => bail!(
            "Unknown agent type: {}. Supported: openclaw, mcp, generic",
            agent
        ),
    }

    Ok(())
}

async fn cmd_status() -> Result<()> {
    let dir = lameduck_dir()?;
    if !dir.exists() {
        println!("lameduck is not initialized. Run `lameduck init` first.");
        return Ok(());
    }

    println!("lameduck status");
    println!("===============");

    // Check if initialized
    println!("Config directory: {:?}", dir);
    println!("Initialized: yes");

    // Check vault
    let master_key = load_master_key(&dir)?;
    let store = TokenStore::new(&dir.join("vault"), master_key)?;
    let services = store.list_services()?;
    println!();
    println!("Protected accounts:");
    if services.is_empty() {
        println!("  (none — run `lameduck auth` to add a service)");
    } else {
        for svc in &services {
            println!("  - {}", svc);
        }
    }

    // Check policy
    let policy_path = dir.join("policy.yaml");
    if policy_path.exists() {
        let policy = parse_policy_file(&policy_path)?;
        println!();
        println!(
            "Policy: {:?} ({})",
            policy_path,
            format!("{:?}", policy.mode).to_lowercase()
        );
    }

    // Check audit log
    let audit_path = dir.join("audit.log");
    if audit_path.exists() {
        let logger = AuditLogger::new(&audit_path)?;
        let recent = logger.read_entries(Some(5), false)?;
        let blocked = logger.read_entries(None, true)?;
        println!();
        println!(
            "Audit log: {} total entries, {} blocked",
            recent.len().max(5),
            blocked.len()
        );
    }

    // Check if proxy is running (simple port check)
    println!();
    match std::net::TcpStream::connect("127.0.0.1:9147") {
        Ok(_) => println!("Proxy: RUNNING on localhost:9147"),
        Err(_) => println!("Proxy: NOT RUNNING (start with `lameduck start`)"),
    }

    Ok(())
}

async fn cmd_policy(action: PolicyAction) -> Result<()> {
    let dir = lameduck_dir()?;
    let policy_path = dir.join("policy.yaml");

    match action {
        PolicyAction::Show => {
            if !policy_path.exists() {
                println!("No policy file found. Run `lameduck init` first.");
                return Ok(());
            }
            let content = std::fs::read_to_string(&policy_path)?;
            println!("{}", content);
        }
        PolicyAction::Set {
            action,
            verdict,
            rate_limit,
        } => {
            if !policy_path.exists() {
                bail!("No policy file found. Run `lameduck init` first.");
            }

            let mut policy = parse_policy_file(&policy_path)?;

            // Parse "gmail.messages.delete" -> service="gmail", action="messages.delete"
            let parts: Vec<&str> = action.splitn(2, '.').collect();
            if parts.len() != 2 {
                bail!(
                    "Invalid action format. Expected: service.action (e.g., gmail.messages.delete)"
                );
            }
            let (service_name, action_name) = (parts[0], parts[1]);

            let verdict_enum = match verdict.to_uppercase().as_str() {
                "ALLOW" => lameduck::policy::Verdict::Allow,
                "DENY" => lameduck::policy::Verdict::Deny,
                _ => bail!("Invalid verdict: {}. Use ALLOW or DENY.", verdict),
            };

            let account = policy
                .accounts
                .get_mut(service_name)
                .context(format!("Unknown service: {}", service_name))?;

            // Update or insert rule
            if let Some(rule) = account.rules.iter_mut().find(|r| r.action == action_name) {
                rule.verdict = verdict_enum;
                rule.rate_limit = rate_limit.clone();
            } else {
                account.rules.push(lameduck::policy::PolicyRule {
                    action: action_name.to_string(),
                    verdict: verdict_enum,
                    rate_limit: rate_limit.clone(),
                });
            }

            let yaml = serde_yaml::to_string(&policy)?;
            std::fs::write(&policy_path, yaml)?;

            println!(
                "Updated: {}.{} = {}{}",
                service_name,
                action_name,
                verdict,
                rate_limit
                    .map(|r| format!(" (rate_limit: {})", r))
                    .unwrap_or_default()
            );
        }
    }

    Ok(())
}

async fn cmd_log(blocked_only: bool, last: Option<usize>) -> Result<()> {
    let dir = lameduck_dir()?;
    let audit_path = dir.join("audit.log");

    let logger = AuditLogger::new(&audit_path)?;
    let entries = logger.read_entries(last.or(Some(50)), blocked_only)?;

    if entries.is_empty() {
        println!("No audit log entries found.");
        return Ok(());
    }

    println!(
        "{:<24} {:<15} {:<12} {:<25} {:<8} {:<6}",
        "TIMESTAMP", "AGENT", "SERVICE", "ACTION", "VERDICT", "ms"
    );
    println!("{}", "-".repeat(92));

    for entry in &entries {
        let ts = if entry.timestamp.len() > 23 {
            &entry.timestamp[..23]
        } else {
            &entry.timestamp
        };
        println!(
            "{:<24} {:<15} {:<12} {:<25} {:<8} {:<6}",
            ts, entry.agent_id, entry.service, entry.action, entry.verdict, entry.latency_ms
        );
    }

    println!();
    println!(
        "Showing {} entries{}.",
        entries.len(),
        if blocked_only { " (blocked only)" } else { "" }
    );

    Ok(())
}

async fn cmd_generate_token(
    agent_id: &str,
    agent_name: &str,
    services: &str,
    ttl_hours: i64,
) -> Result<()> {
    let dir = lameduck_dir()?;
    if !dir.exists() {
        bail!("lameduck not initialized. Run `lameduck init` first.");
    }

    let jwt_secret = load_jwt_secret(&dir)?;
    let jwt_manager = JwtManager::new(&jwt_secret);

    let service_list: Vec<String> = services.split(',').map(|s| s.trim().to_string()).collect();

    let claims = ProxyClaims::new(agent_id, agent_name, service_list, ttl_hours);
    let token = jwt_manager.generate(&claims)?;

    println!("Generated proxy JWT for agent '{}':", agent_name);
    println!();
    println!("{}", token);
    println!();
    println!("Agent ID:  {}", agent_id);
    println!("Services:  {}", services);
    println!("Valid for: {} hours ({} days)", ttl_hours, ttl_hours / 24);
    println!();
    println!("Set this token in your agent's Authorization header:");
    println!("  Authorization: Bearer {}", &token[..40.min(token.len())]);
    println!("  ...(truncated)");

    Ok(())
}

fn load_master_key(dir: &std::path::Path) -> Result<[u8; 32]> {
    let key_path = dir.join("master.key");
    let content = std::fs::read_to_string(&key_path)
        .context("Failed to read master key. Run `lameduck init` first.")?;
    let json: serde_json::Value = serde_json::from_str(&content)?;
    let hex_key = json["key"].as_str().context("Invalid master key format")?;
    let bytes =
        hex::decode(hex_key).map_err(|e| anyhow::anyhow!("Invalid hex in master key: {}", e))?;
    let mut key = [0u8; 32];
    if bytes.len() != 32 {
        bail!("Master key must be 32 bytes, got {}", bytes.len());
    }
    key.copy_from_slice(&bytes);
    Ok(key)
}

fn load_jwt_secret(dir: &std::path::Path) -> Result<Vec<u8>> {
    let path = dir.join("jwt.secret");
    let hex_secret = std::fs::read_to_string(&path)
        .context("Failed to read JWT secret. Run `lameduck init` first.")?;
    hex::decode(hex_secret.trim()).map_err(|e| anyhow::anyhow!("Invalid hex in JWT secret: {}", e))
}

mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }

    pub fn decode(s: &str) -> Result<Vec<u8>, String> {
        if !s.len().is_multiple_of(2) {
            return Err("Odd-length hex string".into());
        }
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
            .collect()
    }
}
