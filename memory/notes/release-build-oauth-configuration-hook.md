---
title: Release builds must preserve compile-time OAuth configuration injection
type: module
scope: "{build.rs,dist-workspace.toml,.github/workflows/**}"
confidence: 1.0
sources: [100]
updated: 2026-12-05
---
OAuth client IDs are embedded by `build.rs` into generated `network_config.rs`; absent build-time values produce placeholder IDs.
The release build exports repository Actions variables through `GITHUB_ENV` before `dist build`, preferring `VERONA_*` IDs with legacy `XION_*` fallback.
`dist-workspace.toml` points `github-build-setup` at `.github/workflows/dist/build-setup.yml`; that hook supplies the export steps reproduced in generated `release.yml`.
When regenerating or replacing release CI, preserve this hook and its ordering for every local-artifact target, rather than editing only the generated workflow.
Verify the environment reaches compilation, not merely the release publishing job; successful packaging alone does not establish usable embedded OAuth defaults.
