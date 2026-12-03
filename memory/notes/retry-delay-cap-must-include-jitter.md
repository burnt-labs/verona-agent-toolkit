---
title: Retry delay ceiling must include jitter
type: gotcha
scope: "src/shared/retry.rs"
confidence: 1.0
sources: [97]
updated: 2026-12-03
---
`max_delay_ms` documents a ceiling on the wait, not just the exponential component.
The checked-out `delay_for_attempt` caps the base first, then adds up to 25% positive jitter; this still violates that contract.
For `RetryConfig::new(10, 1000, 5000, 2.0)` at attempt 3, it can return 5000–6249 ms.
Both `with_retry` and `with_retry_metadata` sleep for this returned duration directly, so the overshoot reaches actual retries.
The existing `test_delay_capped_at_max` disables jitter and therefore misses this path.
Review cap changes with jitter enabled, including saturated schedules; verify both the final ceiling and retained jitter variation rather than only the capped base.
