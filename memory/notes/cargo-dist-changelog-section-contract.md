---
title: Release changelog sections must be unique and cover the package version
type: gotcha
scope: "{CHANGELOG.md,Cargo.toml,tests/changelog.rs,docs/release.md}"
confidence: 0.99
sources: [107]
updated: 2026-12-23
---
Release notes depend on globally unique `## [version]` changelog headings, not merely a valid section for the current release.
`tests/changelog.rs` documents cargo-dist silently dropping the whole changelog on duplicate headings; its `no_version_has_two_sections` checks every heading, including historical versions.
`package_version_has_a_section` also requires a heading matching `CARGO_PKG_VERSION`, so a Cargo.toml version bump needs its changelog section in the same PR, as `docs/release.md` specifies.
Review changelog merges for duplicate historical sections as well as current-version coverage; retain both regression checks.
See [[cargo-dist-workflow-hand-edits]] for the release workflow's separate regeneration contract.
