# Release Process

This document describes how the Verona Agent Toolkit is released.

## Overview

Releases are tag-driven. A person decides the version in an ordinary pull request, and pushing
a tag for that version builds and publishes the release:

| Tool | Purpose |
|------|---------|
| **[cargo-dist](https://axodotdev.github.io/cargo-dist/)** | Builds cross-platform binaries and installers and creates the GitHub Release |

`.github/workflows/release.yml` is a sanctioned exception to the organization's shared workflows
(burnt-labs/github-workflows): no shared flow builds Rust binaries or GitHub Release assets. Its
header lists the gaps. Nothing in the pipeline commits or pushes to the repository.

## Release Flow

```
┌─────────────────────────────────────────────────────────────────┐
│  Release PR (written by a person)                               │
│  • Bumps `version` in Cargo.toml (and Cargo.lock)               │
│  • Adds the CHANGELOG.md section for that version               │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│  PR merged to main                                              │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│  Maintainer pushes a signed tag equal to the version            │
│  (no `v`, e.g. `0.14.2`) at the merge commit                    │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│  The tag push runs release.yml (cargo-dist)                     │
│  • Builds binaries for all platforms                            │
│  • Generates installers and checksums                           │
│  • Creates the GitHub Release with the artifacts attached,      │
│    notes taken from the CHANGELOG.md section                    │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│  ✅ Release Published                                           │
└─────────────────────────────────────────────────────────────────┘
```

## Supported Platforms

Each release includes pre-built binaries for:

| Platform | Target | Archive Format |
|----------|--------|----------------|
| Linux x64 (GNU) | `x86_64-unknown-linux-gnu` | `.tar.xz` |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `.tar.xz` |
| macOS Intel | `x86_64-apple-darwin` | `.tar.xz` |
| macOS Apple Silicon | `aarch64-apple-darwin` | `.tar.xz` |
| Windows x64 | `x86_64-pc-windows-msvc` | `.zip` |

## Commit Requirements

**All commits** must follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>
```

### Version Bump Rules

Nothing computes the version for you; use the commits since the last tag to pick it:

| Commit Type | Version Impact | Example |
|-------------|----------------|---------|
| `feat:` | Minor bump (0.2.0 → 0.3.0) | New features |
| `fix:` | Patch bump (0.2.0 → 0.2.1) | Bug fixes |
| `feat!:` or `BREAKING CHANGE:` | Major bump (0.2.0 → 1.0.0) | Breaking changes |
| `docs:`, `chore:`, `test:`, etc. | No bump | Non-functional changes |

### Examples

```bash
# Minor version bump (new feature)
feat(treasury): add batch withdrawal support

# Patch version bump (bug fix)
fix(auth): handle token refresh edge case

# Major version bump (breaking change)
feat(api)!: redesign callback server interface

BREAKING CHANGE: The callback server now requires explicit port.
```

## For Maintainers

### Releasing a New Version

1. **Open the release PR** on a branch from `main`:
   - Set `version` in `Cargo.toml` and run `cargo check` so `Cargo.lock` follows.
   - Add a `## [X.Y.Z](https://github.com/burnt-labs/verona-agent-toolkit/compare/<previous>...X.Y.Z) (YYYY-MM-DD)`
     section to the top of `CHANGELOG.md` listing the changes since the previous tag
     (`git log <previous>..origin/main --oneline`).
   - Title it `chore(release): X.Y.Z`.

2. **Merge it** once CI is green.

3. **Tag the merge commit** and push the tag:
   ```bash
   git fetch origin main
   git tag -s -m X.Y.Z X.Y.Z origin/main   # check origin/main is the release PR's merge commit
   git push origin X.Y.Z
   ```
   Tags are a bare `X.Y.Z`: no `v` prefix (matching every release since 0.4.1) and no suffix.
   The workflow ignores or rejects any other tag name, because dist expands the tag into shell
   scripts. The tag must equal the `Cargo.toml` version, or dist refuses to build.

4. **Watch the `Release` run** in the [Actions tab](https://github.com/burnt-labs/verona-agent-toolkit/actions).
   It creates the GitHub Release with the binaries, installers and checksums attached.

## Installing from a Release

### Using the Shell Installer (macOS/Linux)

```bash
# Latest version
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/burnt-labs/verona-agent-toolkit/releases/latest/download/verona-agent-toolkit-installer.sh | sh

# Specific version
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/burnt-labs/verona-agent-toolkit/releases/download/v0.3.0/verona-agent-toolkit-installer.sh | sh
```

### Using the PowerShell Installer (Windows)

```powershell
# Latest version
powershell -c "irm https://github.com/burnt-labs/verona-agent-toolkit/releases/latest/download/verona-agent-toolkit-installer.ps1 | iex"

# Specific version
powershell -c "irm https://github.com/burnt-labs/verona-agent-toolkit/releases/download/v0.3.0/verona-agent-toolkit-installer.ps1 | iex"
```

### Manual Installation

Download the appropriate archive from the [Releases page](https://github.com/burnt-labs/verona-agent-toolkit/releases) and extract to a directory in your `PATH`.

## Release Artifacts

Each release includes:

| Artifact | Description |
|----------|-------------|
| `verona-agent-toolkit-*.tar.xz` / `.zip` | Platform-specific binaries |
| `verona-agent-toolkit-installer.sh` | Shell installer (macOS/Linux) |
| `verona-agent-toolkit-installer.ps1` | PowerShell installer (Windows) |
| `*.sha256` | SHA256 checksums |
| `source.tar.gz` | Source code archive |

## Troubleshooting

### Build Failed

1. Check the GitHub Actions logs
2. Common issues:
   - Missing dependencies for cross-compilation
   - Network timeouts
   - Platform-specific code errors

### Re-running a Failed Release

1. Re-run the failed jobs of the `Release` run (`gh run rerun <id> --failed`) when the cause was
   transient.
2. If the build needs a code change, fix it by PR and release the next patch version. Don't move
   or re-push a published tag.

## OAuth Client ID Configuration

The release binaries embed pre-configured OAuth client IDs for both testnet and mainnet. These values are provided at build time via GitHub Actions variables and consumed by `build.rs`.

### Required GitHub Actions variables

In the GitHub repository, configure the following repository **Variables** (not secrets) under:

`Settings → Secrets and variables → Actions → Variables`

- `VERONA_TESTNET_OAUTH_CLIENT_ID` – OAuth client ID for testnet
- `VERONA_MAINNET_OAUTH_CLIENT_ID` – OAuth client ID for mainnet

Optional OAuth API URL overrides (embedded at build time; defaults shown below):

- `VERONA_TESTNET_OAUTH_API_URL` – defaults to `https://oauth2.testnet.burnt.com`
- `VERONA_MAINNET_OAUTH_API_URL` – defaults to `https://oauth2.burnt.com`

Legacy `XION_*` names are accepted as fallback (deprecated).

For local builds, set these in `.env` or the shell environment before `cargo build`. Release builds read the same variables from GitHub Actions.

These map directly to the environment variables read in `build.rs`:

- `VERONA_TESTNET_OAUTH_CLIENT_ID`
- `VERONA_MAINNET_OAUTH_CLIENT_ID`
- `VERONA_TESTNET_OAUTH_API_URL` (optional)
- `VERONA_MAINNET_OAUTH_API_URL` (optional)

The `cargo-dist` workflow (`.github/workflows/release.yml`) uses `github-build-setup` (configured in `dist-workspace.toml`) to inject these variables into the build environment before `dist build` runs. If either variable is missing, the binaries will fall back to placeholder client IDs and OAuth flows will not work correctly in production.

## Triggering Model

- `release.yml` runs on pushes of bare `X.Y.Z` tags (`[0-9]+.[0-9]+.[0-9]+`), and on pull
  requests, where it only runs `dist plan`.
- A tag pushed by a person starts the workflow. Tags created with the Actions `GITHUB_TOKEN`
  would not, which is why the old release-please setup had to dispatch it instead.
- The organization does not let GitHub Actions open pull requests, so no bot maintains a version
  pull request: the release PR is written by hand.

## Configuration Files

| File | Purpose |
|------|---------|
| `dist-workspace.toml` | cargo-dist configuration (targets, installers, build setup, runners, action pins) |
| `.github/workflows/release.yml` | Binary build and release, generated by cargo-dist plus hand edits (exception header, strict tag trigger, tag validation) |
| `.github/workflows/dist/build-setup.yml` | Build steps dist injects before `dist build` (OAuth client IDs) |

## See Also

- [CONTRIBUTING.md](../CONTRIBUTING.md) - Commit conventions and PR process
- [cargo-dist documentation](https://axodotdev.github.io/cargo-dist/)
