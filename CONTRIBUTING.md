# Contributing to lameduck

Thanks for your interest in contributing to lameduck! This project helps protect consumers from over-permissioned AI agents.

## Development Setup

1. Install Rust (stable): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
2. Clone the repo: `git clone https://github.com/lameduck-security/lameduck.git`
3. Build: `cargo build`
4. Test: `cargo test`

## Code Style

- Run `cargo fmt` before committing
- Run `cargo clippy` and fix all warnings
- No `unsafe` blocks
- No `unwrap()` in production code (tests are fine)
- Use `thiserror` for library errors, `anyhow` for CLI errors
- Use `tracing` for structured logging

## Pull Request Process

1. Fork the repository
2. Create a feature branch from `main`
3. Write tests for new functionality
4. Ensure `cargo test`, `cargo fmt --check`, and `cargo clippy` pass
5. Submit a PR with a clear description of the change

## What We're Looking For

- Bug fixes with regression tests
- New service integrations (e.g., Microsoft 365, Notion)
- Policy engine improvements
- Documentation improvements
- Security hardening

## Commit Messages

Use clear, descriptive commit messages:
- `fix: prevent policy bypass when action contains URL-encoded characters`
- `feat: add Slack OAuth scope reduction`
- `docs: add architecture diagram to README`

## License

By contributing, you agree that your contributions will be licensed under the GPLv3 license.
