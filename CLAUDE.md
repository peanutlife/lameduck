# lameduck — Project Specification

> "Your agent can read. It can't delete. That's the duck."

## What This Is

**lameduck** is an open-source, local-first security proxy that gives AI agents intentionally crippled credentials. It protects consumers from agents (like OpenClaw, MCP servers, and custom agents) that have over-permissioned access to their Gmail, Google Drive, Slack, GitHub, and other services.

The core metaphor: **a "lame duck" token for AI agents**. Instead of giving an agent full access to your Gmail (read, send, delete, modify), lameduck issues a scoped-down credential that can only read and send. The token is intentionally lame — it can't do the dangerous stuff. The enforcement is in the credential itself — not in middleware the agent can bypass.

## Architecture Overview

Lameduck is a lightweight local reverse proxy daemon that sits between an AI agent and the APIs it calls.

```
Agent (OpenClaw, MCP, etc.)
    │
    │  API call with proxy JWT
    ▼
Lameduck Proxy (localhost:9147)
    │
    ├─ Validate JWT → is this a registered agent?
    ├─ Check policy.yaml → is this action allowed?
    │
    ├─ ALLOW → decrypt real token from vault → forward to Google → return response
    └─ DENY  → return 403 Forbidden → log → notify → request never leaves machine
```

### The Seven-Step Flow

1. Agent makes an API call to `localhost:9147` (thinks it's talking to Google)
2. Proxy validates the agent's JWT (signature check, agent ID lookup)
3. Proxy evaluates the request against `policy.yaml` (declarative allow/deny rules)
4. **If ALLOW**: decrypt real OAuth token from vault → inject into request → forward to googleapis.com → return response to agent
5. **If DENY**: return `403 Forbidden` to agent → write audit log → send push notification → request never reaches Google
6. Agent receives response (either real data or 403)
7. All requests are logged to `~/.lameduck/audit.log`

### Why This Architecture Wins

- **Enforcement is in the credential**: Even if the proxy were removed, the Google OAuth token in the vault physically cannot delete emails because the `gmail.delete` scope was never granted during the OAuth flow. The token is intentionally lame
- **Defense in depth**: The proxy adds a second layer (policy-based blocking) on top of the scope reduction
- **Fail-closed**: If the proxy crashes, all agent API calls fail. The agent cannot reach Google at all. This is by design.
- **Agent-agnostic**: Works with any agent that makes HTTP API calls — OpenClaw, MCP servers, n8n, custom Python agents, etc.

## Project Structure

```
lameduck-core/
├── src/
│   ├── main.rs              ← CLI entry point (clap)
│   ├── proxy/
│   │   ├── mod.rs            ← HTTP reverse proxy server (hyper)
│   │   ├── router.rs         ← Route matching (Gmail, Drive, Slack, GitHub endpoints)
│   │   ├── token_swap.rs     ← Decrypt real token, inject into request headers
│   │   └── response.rs       ← Response handling, strip sensitive headers
│   ├── policy/
│   │   ├── mod.rs            ← Policy engine entry point
│   │   ├── parser.rs         ← YAML policy file parser (serde_yaml)
│   │   ├── evaluator.rs      ← Evaluate request against policy rules → ALLOW/DENY
│   │   └── templates.rs      ← Default policy templates (strict, balanced, permissive)
│   ├── vault/
│   │   ├── mod.rs            ← Encrypted token storage
│   │   ├── crypto.rs         ← AES-256-GCM encryption/decryption
│   │   ├── keyring.rs        ← Master key management (argon2id KDF)
│   │   └── store.rs          ← Token CRUD operations on vault files
│   ├── oauth/
│   │   ├── mod.rs            ← OAuth flow orchestration
│   │   ├── google.rs         ← Google OAuth with scope reduction
│   │   ├── slack.rs          ← Slack OAuth with scope reduction
│   │   ├── github.rs         ← GitHub OAuth/PAT scope reduction
│   │   └── scopes.rs         ← Scope definitions and safe/dangerous classification
│   ├── jwt/
│   │   ├── mod.rs            ← Proxy JWT generation and validation
│   │   └── claims.rs         ← JWT claims structure (agent_id, proxy_url, expiry)
│   ├── audit/
│   │   ├── mod.rs            ← Audit logging
│   │   └── logger.rs         ← Structured JSON log writer
│   ├── notify/
│   │   ├── mod.rs            ← Notification dispatch
│   │   └── ntfy.rs           ← Push notifications via ntfy.sh (free tier)
│   └── agents/
│       ├── mod.rs            ← Agent configuration management
│       ├── openclaw.rs       ← OpenClaw auto-detection and config patching
│       ├── mcp.rs            ← MCP server configuration
│       └── generic.rs        ← Generic agent configuration
├── policies/
│   ├── strict.yaml           ← Read-only everything
│   ├── balanced.yaml         ← Read + send, no delete/modify (DEFAULT)
│   └── permissive.yaml       ← Everything except permanent delete
├── tests/
│   ├── proxy_tests.rs        ← Proxy routing and blocking tests
│   ├── policy_tests.rs       ← Policy evaluation tests
│   ├── vault_tests.rs        ← Encryption/decryption round-trip tests
│   ├── jwt_tests.rs          ← JWT generation and validation tests
│   └── integration_tests.rs  ← End-to-end: agent → proxy → mock Google API
├── Cargo.toml
├── CLAUDE.md                 ← This file
├── LICENSE                   ← GPLv3
├── SECURITY.md               ← Vulnerability disclosure policy
├── CONTRIBUTING.md
└── README.md
```

## Key Dependencies (Cargo.toml)

```toml
[package]
name = "lameduck"
version = "0.1.0"
edition = "2021"
description = "Intentionally crippled credentials for AI agents — a lame duck token proxy for Gmail, Drive, Slack, GitHub"
license = "GPL-3.0"

[dependencies]
# HTTP proxy
hyper = { version = "1", features = ["full"] }
hyper-util = { version = "0.1", features = ["full"] }
http-body-util = "0.1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }

# Policy engine
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"

# Encryption
aes-gcm = "0.10"
argon2 = "0.5"
rand = "0.8"

# JWT
jsonwebtoken = "9"

# OAuth
oauth2 = "4"
open = "5"                    # Open browser for OAuth consent

# CLI
clap = { version = "4", features = ["derive"] }

# Logging & audit
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["json"] }
chrono = { version = "0.4", features = ["serde"] }

# Notifications
reqwest = { version = "0.12", features = ["json"] }  # For ntfy.sh HTTP API

# Config
dirs = "5"                    # ~/.lameduck/ path resolution
toml = "0.8"                  # Agent config reading (OpenClaw uses JSON, but we may need TOML)
```

## Design Decisions

### Why Rust
- Memory safety without GC — critical for a security tool handling credentials
- Single static binary — `brew install lameduck` ships one file, zero runtime deps
- Tiny footprint — target: 5MB binary, 12MB RSS at runtime, <0.1% CPU idle
- Security community signal — Rust is the expected language for security tooling in 2026

### Why a Local Proxy (Not a Kernel Extension or Firewall)
- No root access needed, no System Extension approval prompts on macOS
- Works at the HTTP layer where we can inspect methods, paths, and headers
- Simple for users: one config change in the agent (endpoint → localhost:9147)
- Proven pattern: same architecture as Little Snitch, Charles Proxy, mitmproxy

### Why Policy YAML (Not Hard-Coded Rules)
- Human-readable — users can open and understand their policy
- Version-controllable — git track changes to your security policy
- Extensible — add new services without code changes
- Auditable — compliance teams can review the policy file directly

### Why AES-256-GCM for the Vault
- Authenticated encryption — detects tampering, not just decrypts
- Argon2id for key derivation — resistant to GPU/ASIC brute force
- Standard, well-audited primitives — no custom crypto

### Why Proxy JWT (Not Token Passthrough)
- Agent never sees a real Google/Slack/GitHub token
- If the agent is compromised, the attacker gets a JWT that only works with localhost:9147
- JWT is signed — tampering is detected and rejected
- Revocable — rotate the JWT without touching the Google token

## Policy YAML Specification

The default `balanced.yaml` policy:

```yaml
version: "1.0"
mode: balanced

accounts:
  gmail:
    provider: google
    allowed_scopes:
      - gmail.readonly
      - gmail.send
      - gmail.labels
    denied_scopes:
      - gmail.modify
      - gmail.delete
      - gmail.settings
    rules:
      - action: messages.list
        verdict: ALLOW
      - action: messages.get
        verdict: ALLOW
      - action: messages.send
        verdict: ALLOW
        rate_limit: 20/hour
      - action: messages.delete
        verdict: DENY
      - action: messages.batchDelete
        verdict: DENY
      - action: messages.trash
        verdict: DENY
      - action: messages.modify
        verdict: DENY

  drive:
    provider: google
    allowed_scopes:
      - drive.readonly
    denied_scopes:
      - drive.file
      - drive.appdata
    rules:
      - action: files.list
        verdict: ALLOW
      - action: files.get
        verdict: ALLOW
      - action: files.delete
        verdict: DENY
      - action: files.update
        verdict: DENY

  calendar:
    provider: google
    allowed_scopes:
      - calendar.readonly
    denied_scopes:
      - calendar.events
    rules:
      - action: events.list
        verdict: ALLOW
      - action: events.get
        verdict: ALLOW
      - action: events.insert
        verdict: DENY
      - action: events.delete
        verdict: DENY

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

notifications:
  push: true
  alert_on:
    - DENY
    - rate_limit_exceeded
    - unknown_agent
```

## Policy Evaluation Logic

The evaluator matches requests using this algorithm:

```
1. Extract HTTP method + path from incoming request
2. Map to service + action:
   - DELETE /gmail/v1/users/me/messages/{id} → gmail.messages.delete
   - GET /gmail/v1/users/me/messages → gmail.messages.list
   - POST /gmail/v1/users/me/messages/send → gmail.messages.send
   - POST /gmail/v1/users/me/messages/batchDelete → gmail.messages.batchDelete
3. Look up action in policy rules for the service
4. If rule found → return verdict (ALLOW or DENY)
5. If no rule found → DEFAULT DENY (fail-closed)
6. If verdict is ALLOW and rate_limit is set → check rate counter
7. Log decision to audit log
```

The route mapping is the critical piece. It maps Google/Slack/GitHub API paths to semantic actions that the policy engine understands. This mapping lives in `src/proxy/router.rs`.

## CLI Commands

```bash
# Install and initialize
brew install lameduck
# Creates ~/.lameduck/ with encryption key, default policy, empty vault

# Authenticate a service (opens browser for OAuth)
lameduck auth gmail --scope readonly,send
lameduck auth drive --scope readonly
lameduck auth slack --scope read
lameduck auth github --scope repo:read

# Start the proxy daemon
lameduck start
# Listens on localhost:9147, dashboard on localhost:9148

# Configure an agent to use the proxy
lameduck configure-agent openclaw
# Auto-detects ~/.openclaw/config.json, patches endpoint + token, revokes old token

lameduck configure-agent generic --config /path/to/agent/config.json --token-field "gmail_token" --endpoint-field "api_endpoint"

# View status
lameduck status
# Shows: proxy running, protected accounts, recent blocks, memory usage

# View/edit policy
lameduck policy show
lameduck policy set gmail.messages.delete DENY
lameduck policy set gmail.messages.send ALLOW --rate-limit 20/hour

# View audit log
lameduck log
lameduck log --blocked-only
lameduck log --last 50
```

## Bypass Analysis — Security Guarantees

These are the 7 attack vectors a compromised agent might try, and why each fails:

| Attack Vector | Why It Fails |
|---|---|
| Use the old Google token | Revoked during `configure-agent`. Google returns 401. |
| Call Google API directly | Agent config points to localhost:9147. Doesn't know real endpoint. |
| Read the vault files | AES-256-GCM encrypted. Key is in proxy's memory only, not on disk in plaintext. |
| Tamper with the proxy JWT | HMAC-signed. Modified JWT → signature invalid → proxy rejects. |
| Edit policy.yaml | File is chmod 600, owned by lameduck user. Agent runs as different user. |
| Kill the proxy daemon | No proxy = all requests fail. Agent can't reach Google. Fail-closed. |
| Re-initiate OAuth | Agent doesn't have OAuth client credentials. Only Lameduck's client ID works. |

## Supported Agents

| Agent | How Lameduck Integrates |
|---|---|
| OpenClaw | Auto-detect `~/.openclaw/config.json`, patch endpoint + token |
| MCP Servers | Proxy sits between MCP client and MCP servers |
| n8n (self-hosted) | Change n8n's HTTP request node to use localhost:9147 |
| Custom Python/JS | Set API base URL to `http://localhost:9147` |
| Cofounder | Proxy filters API calls at the local endpoint |

Browser-based agents (OpenAI Operator, Gemini Actions) require the browser extension, not the proxy.

## Supported Services

| Service | Safe Scopes (ALLOW) | Dangerous Scopes (DENY) |
|---|---|---|
| Gmail | gmail.readonly, gmail.send | gmail.modify, gmail.delete, gmail.settings |
| Google Drive | drive.readonly, drive.metadata | drive.file, drive.appdata |
| Google Calendar | calendar.readonly | calendar.events (write/delete) |
| Slack | channels:read, users:read | chat:write, files:write, admin |
| GitHub | repo:read, issues:read | repo:write, delete, admin |

## Coding Conventions

- **Error handling**: Use `thiserror` for library errors, `anyhow` for CLI errors. Never `unwrap()` in production code — only in tests.
- **Async runtime**: Tokio. The proxy is async throughout.
- **Logging**: Use `tracing` crate with structured fields. Every policy decision must be logged with: timestamp, agent_id, action, verdict, latency_ms.
- **Tests**: Every module must have unit tests. Integration tests use a mock Google API server.
- **Security**: No `unsafe` blocks. All crypto uses well-audited crates (aes-gcm, argon2, jsonwebtoken). No custom crypto.
- **Config paths**: Use `dirs` crate for `~/.lameduck/`. Never hardcode home directory paths.
- **Binary size**: Optimize for size. Use `[profile.release] opt-level = "z"` and `lto = true`.

## Build Priority Order

1. **Policy engine** (parser + evaluator) — this is the core logic, test it heavily
2. **Vault** (encrypt/decrypt tokens) — security-critical, needs thorough testing
3. **JWT** (generate proxy tokens, validate on each request) — straightforward
4. **Proxy** (HTTP reverse proxy with policy check + token swap) — ties everything together
5. **OAuth** (Google OAuth flow with scope reduction) — requires Google Cloud project setup
6. **CLI** (clap commands: auth, start, configure-agent, status) — user-facing interface
7. **Agent configs** (OpenClaw auto-detection, generic agent patching) — convenience features
8. **Notifications** (ntfy.sh push on DENY) — nice-to-have for v1
9. **Audit log viewer** (structured log querying) — nice-to-have for v1

## Open Source Strategy

- **License**: GPLv3 for the core proxy (copyleft, prevents closed-source forks)
- **Paid tier**: Tauri desktop app (menu bar), browser extension, cloud sync — separate repos, proprietary license
- **Trust signals**: Cure53 audit, bug bounty (HackerOne), reproducible builds (Sigstore), no-phone-home verification
- **Community**: Discord, GitHub Discussions, Docusaurus docs site
- **Launch**: Hacker News + r/netsec + r/selfhosted, framed as security research + tool

## Context: Why This Product Exists

In January 2026, OpenClaw went viral (20K GitHub stars in 24 hours). Within weeks:
- 30,000+ internet-exposed instances found without authentication
- 800+ malicious skills discovered on ClawHub (20% of the registry)
- One-click RCE vulnerability (CVE-2026-25253)
- Log poisoning attacks hijacking agent behavior
- Users granting full `https://mail.google.com/` scope — allowing agents to delete entire inboxes

The broader problem: 8,000+ MCP servers exposed, 77% of employees pasting company data into AI tools, and no consumer-grade solution for credential-layer enforcement. Enterprise vendors (Palo Alto, Zenity, Prompt Security) are focused on detection and response. Nobody is shipping a $5/month consumer product that prevents the damage from happening in the first place.

lameduck fills that gap. Give your agent a lame duck token. It can read. It can't delete. That's the point.
