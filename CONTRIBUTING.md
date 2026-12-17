# Contributing to Verona Agent Toolkit

Thank you for your interest in contributing! This guide will help you get started.

## Quick Links

- [Development Setup](#development-setup)
- [Code Standards](#code-standards)
- [Pull Request Process](#pull-request-process)
- [Testing Guidelines](#testing-guidelines)
- [Release Process](#release-process)

## Development Setup

### Prerequisites

- Rust 1.75 or higher
- OpenSSL development libraries
- Git

### Getting Started

```bash
# Clone the repository
git clone https://github.com/burnt-labs/verona-agent-toolkit
cd verona-agent-toolkit

# Build
cargo build

# Run tests
cargo test

# (Optional) Enable shell completion for easier CLI usage
cargo run -- completions --install

# Configure OAuth (required for integration testing)
cp .env.example .env
# Edit .env with your OAuth Client IDs (VERONA_TESTNET_OAUTH_CLIENT_ID, VERONA_MAINNET_OAUTH_CLIENT_ID)
```

## Code Standards

### Formatting & Linting

```bash
# Format code (REQUIRED before commits)
cargo fmt

# Run clippy (REQUIRED before commits)
cargo clippy --all-targets --all-features -- -D warnings
```

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/). This is **required**: the maintainer picks
the next release version from the commit types (see [Commit Requirements for Releases](#commit-requirements-for-releases)).

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

**Types and Version Impact:**

| Type | Version Bump | Description |
|------|--------------|-------------|
| `feat` | Minor (0.2.0 → 0.3.0) | New feature |
| `fix` | Patch (0.2.0 → 0.2.1) | Bug fix |
| `feat!` or `fix!` | Major (0.2.0 → 1.0.0) | Breaking change |
| `docs` | None | Documentation only |
| `style` | None | Code style (formatting, semicolons) |
| `refactor` | None | Code refactoring |
| `perf` | Patch | Performance improvement |
| `test` | None | Adding/updating tests |
| `chore` | None | Maintenance tasks |
| `ci` | None | CI/CD changes |

**Scope (optional):** `oauth`, `treasury`, `cli`, `config`, `api`, etc.

**Examples:**
```
feat(treasury): add batch withdrawal support
fix(auth): handle token refresh edge case
docs(readme): update installation instructions
test(pkce): add unit tests for verifier generation
chore(deps): update reqwest to 0.12
ci(release): add cargo-dist configuration
```

**Breaking Changes:**
```
feat(api)!: change callback server port signature

BREAKING CHANGE: The callback server now requires explicit port configuration.
```

or use `!` after the type:
```
feat!: redesign CLI output format
```

### Error Handling

Use `thiserror` for custom errors:

```rust
#[derive(Debug, thiserror::Error)]
pub enum MyError {
    #[error("Failed to process: {0}")]
    ProcessingFailed(String),
}
```

Use `anyhow` for error propagation:

```rust
use anyhow::{Context, Result};

pub fn my_function() -> Result<()> {
    let data = load_data().context("Failed to load data")?;
    process_data(&data).context("Failed to process data")?;
    Ok(())
}
```

### CLI Output

All commands must output JSON:

```rust
pub fn output_json<T: Serialize>(data: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(data)?;
    println!("{}", json);
    Ok(())
}
```

## Testing Guidelines

### Running Tests

```bash
# Run all tests (Rust unit/integration tests)
cargo test

# Run specific test
cargo test test_pkce_verifier_length

# Run with output
cargo test -- --nocapture
```

E2E bash scripts live in `tests/` (e.g. `e2e_treasury_lifecycle.sh`); run them manually when testing full flows.

### Test Serialization Rules

**CRITICAL**: Tests that modify `VERONA_CI_ENCRYPTION_KEY` environment variable 
MUST use `#[serial(encryption_key)]` to prevent race conditions in CI.

```rust
// CORRECT
#[test]
#[serial(encryption_key)]
fn test_something() {
    let original = env::var(ENV_KEY_NAME).ok();
    env::set_var(ENV_KEY_NAME, "test_key");
    // ... test code ...
    restore_key(original);
}

// WRONG - Different serial group, allows parallel execution
#[test]
#[serial]  // NOT the same as #[serial(encryption_key)]!
fn test_something_bad() { ... }
```

### CI Environment

In CI, `VERONA_CI_ENCRYPTION_KEY` is pre-configured. Local development uses 
machine ID for key derivation automatically.

## Pull Request Process

1. **Fork** the repository
2. **Create a branch** from `main` (use `feature/*` or `fix/*` for clarity)
3. **Make changes** following code standards
4. **Add tests** for new functionality
5. **Run pre-commit checks**:
   ```bash
   cargo fmt
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test
   ```
6. **Update documentation** if needed
7. **Submit pull request**

### PR Requirements

- All tests pass
- No clippy warnings
- Code is formatted
- Documentation updated for user-facing changes
- Commit messages follow conventions

## Project Structure

```
verona-agent-toolkit/
├── src/
│   ├── main.rs          # CLI entry point
│   ├── lib.rs           # Library exports
│   ├── cli/             # CLI commands
│   ├── oauth/           # OAuth2 implementation
│   ├── api/             # API clients
│   ├── treasury/        # Treasury management
│   ├── config/          # Configuration
│   ├── utils/           # Utilities
│   └── asset_builder/   # CW721 NFT / Asset Builder
├── tests/               # All test scripts and integration tests
│   ├── e2e_*.sh         # E2E test scripts (e.g. e2e_treasury_lifecycle.sh)
│   ├── *_integration_test.rs
│   └── archived/        # Archived/legacy test scripts
├── scripts/             # Build and utility scripts (not tests)
├── .mstar/              # Harness (see .mstar/AGENTS.md): status.json, plans/, knowledge/
├── .agents/             # Codex/Cursor skill context (see .agents/AGENTS.md)
├── docs/                # CLI reference, error codes, release process
└── logs/                # Dev-time logs (git-ignored)
```

- **tests/**: E2E scripts should be named `e2e_*.sh`. Do not put test scripts in `scripts/`.
- **.mstar/**: `.mstar/status.json` (roadmap/progress), `.mstar/plans/` (plans, archived, reports), `.mstar/knowledge/` (design SSOT); see `.mstar/AGENTS.md`.
- **.agents/**: Skill install conventions — `.agents/AGENTS.md` (skills SSOT: [verona-dev-plugin](https://github.com/burnt-labs/verona-dev-plugin)).

## Adding New Features

### New CLI Command

1. Add command handler in `src/cli/`
2. Add enum variant in `src/cli/mod.rs`
3. Implement logic in appropriate module
4. Add tests
5. Update documentation

### New Module

1. Create module directory in `src/`
2. Add `mod.rs` with public API
3. Update `src/lib.rs` or parent module
4. Add tests
5. Update `AGENTS.md` if needed

## Documentation Standards

- **Document all public APIs** with rustdoc comments
- **Include examples** in documentation
- **Update README.md** for user-facing changes
- **Update AGENTS.md / CLAUDE.md** for development guidelines
- **Key docs**: `docs/cli-reference.md`, `docs/ERROR-CODES.md`, `docs/QUICK-REFERENCE.md`, `docs/skills-guide.md`, `docs/release.md`

```rust
/// Generates a PKCE challenge for OAuth2 security.
///
/// # Arguments
/// * `verifier` - PKCE verifier string
///
/// # Returns
/// Base64URL-encoded challenge string
///
/// # Example
/// ```
/// let challenge = generate_pkce_challenge("verifier")?;
/// ```
pub fn generate_pkce_challenge(verifier: &str) -> Result<String> {
    // Implementation
}
```

## Security Guidelines

- Never log sensitive data (tokens, credentials)
- Use secure storage for sensitive information
- Validate all external inputs
- Use HTTPS for all external communications
- **Do not delete** `~/.verona-toolkit/credentials/*.enc` unless explicitly requested (they hold long-lived refresh tokens)
- **Do not run** `auth logout` in tests or automation unless explicitly requested
- See AGENTS.md / CLAUDE.md for full security and credential rules

### Protected Treasury (Tests & Scripts)

Treat Treasury `xion17vg5l9za4768g0hnxezltgnu4h7eleqdcmwark2uuz2s4z5q4dfsr80vvm` as **write-protected**. Do not fund, withdraw, or modify grants/fees for this address in tests or e2e scripts.

## Release Process

Releases are tag-driven and built by **[cargo-dist](https://axodotdev.github.io/cargo-dist/)**,
which builds cross-platform binaries and installers and creates the GitHub Release.

See the full [Release Process Documentation](docs/release.md) for details.

### Release Flow

```
1. Developer commits (conventional commits required)
2. PR merged to main
3. A maintainer opens a release PR: version in Cargo.toml, CHANGELOG.md section
4. Release PR merged
5. Maintainer pushes a signed tag equal to the version (no `v`, e.g. 0.14.2)
6. The tag push runs cargo-dist, which builds and publishes the release
```

### Commit Requirements for Releases

- **All commits** must follow conventional commits format; the maintainer picks the next version
  from them
- `feat:` commits → minor version bump
- `fix:` commits → patch version bump
- `feat!:` or `BREAKING CHANGE:` → major version bump
- `chore:`, `docs:`, `test:`, etc. → no version bump on their own

## Getting Help

- **GitHub Issues**: Bug reports and feature requests
- **Code Review**: All PRs reviewed by maintainers
- **Documentation**: See `.mstar/knowledge/` and `.mstar/plans/` for implementation notes; `docs/` for CLI reference, error codes, and release process
- **Release Process**: See `docs/release.md`
- **Agent/Contributor setup**: See `INSTALL-FOR-AGENTS.md` for AI agent installation

## License

By contributing, you agree that your contributions will be licensed under the Apache License 2.0.

---

Thank you for contributing! 🎉
