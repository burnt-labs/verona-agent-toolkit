# Team memory index

_Generated; do not edit by hand. Read full notes with memory_read._

## gotcha
- **Retry delay ceiling must include jitter** (`retry-delay-cap-must-include-jitter`) ["src/shared/retry.rs"] — `max_delay_ms` documents a ceiling on the wait, not just the

## module
- **Release builds must preserve compile-time OAuth configuration injection** (`release-build-oauth-configuration-hook`) ["{build.rs,dist-workspace.toml,.github/workflows/**}"] — OAuth client IDs are embedded by `build.rs` into generated `
