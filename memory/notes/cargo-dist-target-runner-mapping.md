---
title: Release build runners come from cargo-dist target mappings
type: module
scope: "{dist-workspace.toml,.github/workflows/release.yml}"
confidence: 0.99
sources: [105]
updated: 2026-12-23
---
`release.yml` gets its local-artifact matrix from the plan manifest and uses `runs-on: ${{ matrix.runner }}`; target runner changes belong in `[dist.github-custom-runners]`, not a static YAML matrix.
Every configured target has an explicit mapping: Linux uses architecture-matched Ubicloud Ubuntu 22.04 images to preserve the glibc floor, while both macOS targets use `macos-latest-arm64`.
The Windows target specifies a Linux host for cargo-xwin; Intel macOS specifies an ARM macOS host for cross-compilation.
The target-scoped apt `llvm` dependency supplies `llvm-ar` for Windows C dependency builds on Ubicloud.
When changing targets or runners, preserve the explicit host/target distinction and review the associated cross-build dependencies rather than assuming the target OS must match the runner OS.
See [[cargo-dist-action-pin-source]] for the other release configuration source-of-truth contract.
