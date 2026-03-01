# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability in lameduck, please report it responsibly.

**Do NOT open a public GitHub issue for security vulnerabilities.**

### How to Report

1. Email: security@lameduck.dev
2. Include a detailed description of the vulnerability
3. Include steps to reproduce if possible
4. Include the version of lameduck affected

### What to Expect

- Acknowledgment within 48 hours
- Status update within 7 days
- Fix timeline within 90 days of confirmation
- Credit in the security advisory (unless you prefer anonymity)

### Scope

The following are in scope:
- Token vault encryption bypass
- Policy evaluation bypass
- JWT forgery or validation bypass
- Proxy bypass allowing direct API access
- Information leakage of stored credentials
- Privilege escalation

### Out of Scope

- Denial of service against the local proxy (it's localhost-only)
- Attacks requiring physical access to the machine
- Social engineering

## Security Design

lameduck is designed with defense in depth:

1. **Credential-layer enforcement**: OAuth tokens are issued with reduced scopes. Even without the proxy, the token physically cannot perform dangerous operations.
2. **Policy-layer enforcement**: The proxy evaluates every request against a declarative policy before forwarding.
3. **Fail-closed**: If the proxy crashes, all agent API calls fail. No request reaches the upstream API.
4. **Authenticated encryption**: All tokens at rest are encrypted with AES-256-GCM. Key derivation uses Argon2id.
5. **No unsafe code**: The entire codebase is written in safe Rust with no `unsafe` blocks.
