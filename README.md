# lameduck

> Your agent can read. It can't delete. That's the duck.

**lameduck** is an open-source, local-first security proxy that gives AI agents intentionally crippled credentials. It protects you from agents (like OpenClaw, MCP servers, and custom agents) that have over-permissioned access to your Gmail, Google Drive, Slack, GitHub, and other services.

## The Problem

AI agents need API access to be useful. But most agents request far more permissions than they need. A Gmail agent that only needs to read emails might have full `gmail.modify` and `gmail.delete` scopes — meaning a bug, prompt injection, or malicious plugin could delete your entire inbox.

## The Solution

lameduck issues **intentionally crippled credentials** to your AI agents. Instead of full access, the agent gets a scoped-down token that can only do what you've allowed. The enforcement is in the credential itself — not in middleware the agent can bypass.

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
    ├─ ALLOW → decrypt real token → forward to Google → return response
    └─ DENY  → return 403 → log → notify → request never leaves machine
```

## Quick Start

```bash
# Install
cargo install lameduck

# Initialize (creates ~/.lameduck/ with encryption key and default policy)
lameduck init

# Authenticate with Gmail (opens browser, requests only safe scopes)
lameduck auth gmail --scope readonly,send

# Start the proxy
lameduck start

# Configure your agent to use the proxy
lameduck configure-agent openclaw
```

Your agent now talks to `localhost:9147` instead of Google directly. It can read emails and send them, but it **cannot** delete, modify, or change settings. The token literally doesn't have those permissions.

## Supported Services

| Service | Safe Scopes (ALLOW) | Dangerous Scopes (DENY) |
|---|---|---|
| Gmail | gmail.readonly, gmail.send | gmail.modify, gmail.delete, gmail.settings |
| Google Drive | drive.readonly, drive.metadata | drive.file, drive.appdata |
| Google Calendar | calendar.readonly | calendar.events (write/delete) |
| Slack | channels:read, users:read | chat:write, files:write, admin |
| GitHub | repo:read, issues:read | repo:write, delete, admin |

## Supported Agents

| Agent | Integration |
|---|---|
| OpenClaw | Auto-detection and config patching |
| MCP Servers | Proxy sits between MCP client and servers |
| n8n (self-hosted) | Change HTTP request node to localhost:9147 |
| Custom Python/JS | Set API base URL to `http://localhost:9147` |

## Policy

lameduck ships with three policy templates:

- **strict** — Read-only everything. No writes, sends, or modifications.
- **balanced** (default) — Read + send, no delete/modify.
- **permissive** — Everything except permanent delete.

Policies are human-readable YAML files you can customize:

```yaml
accounts:
  gmail:
    rules:
      - action: messages.list
        verdict: ALLOW
      - action: messages.send
        verdict: ALLOW
        rate_limit: 20/hour
      - action: messages.delete
        verdict: DENY
```

## Security Model

| Attack Vector | Why It Fails |
|---|---|
| Use the old Google token | Revoked during setup. Google returns 401. |
| Call Google API directly | Agent config points to localhost. Doesn't know real endpoint. |
| Read the vault files | AES-256-GCM encrypted. Key in proxy memory only. |
| Tamper with the proxy JWT | HMAC-signed. Modification detected and rejected. |
| Edit policy.yaml | File is chmod 600. Agent runs as different user. |
| Kill the proxy | No proxy = all requests fail. Fail-closed by design. |
| Re-initiate OAuth | Agent doesn't have OAuth client credentials. |

## Building from Source

```bash
git clone https://github.com/lameduck-security/lameduck.git
cd lameduck
cargo build --release
# Binary at target/release/lameduck (~5MB)
```

## License

GPLv3. See [LICENSE](LICENSE) for details.
