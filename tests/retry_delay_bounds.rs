//! Bounds on the wait `RetryConfig::delay_for_attempt` returns.
//!
//! `max_delay_ms` is documented as the maximum delay between retries, so a
//! jittered wait must never exceed it. Jitter is random, so the jittered checks
//! sample many waits through the public API; the exact low/mid/high roll cases
//! are unit tests next to the implementation in `src/shared/retry.rs`.

use std::collections::BTreeSet;
use std::time::Duration;

use verona_agent_toolkit::shared::retry::RetryConfig;

/// Samples per attempt. On a window of 1250 possible values, 2000 samples make
/// a false pass or a false failure of the assertions below vanishingly unlikely.
const SAMPLES: usize = 2000;

fn sample_ms(config: &RetryConfig, attempt: u32) -> Vec<u64> {
    (0..SAMPLES)
        .map(|_| config.delay_for_attempt(attempt).as_millis() as u64)
        .collect()
}

#[test]
fn jittered_waits_never_exceed_max_delay() {
    let configs = [
        RetryConfig::new(10, 1000, 5000, 2.0),
        RetryConfig::default(),
        RetryConfig::fast(),
        RetryConfig::patient(),
    ];
    for config in &configs {
        assert!(config.jitter, "jitter is on by default");
        for attempt in 0..16 {
            let worst = sample_ms(config, attempt).into_iter().max().unwrap();
            assert!(
                worst <= config.max_delay_ms,
                "attempt {attempt} of {config:?} waited {worst} ms, above max_delay_ms {}",
                config.max_delay_ms
            );
        }
    }
}

#[test]
fn jittered_waits_at_the_cap_still_vary() {
    let config = RetryConfig::new(10, 1000, 5000, 2.0);
    // Attempt 3 onwards saturates the 5000 ms cap (1000 * 2^3 = 8000).
    for attempt in 3..8 {
        let waits = sample_ms(&config, attempt);
        let distinct: BTreeSet<u64> = waits.iter().copied().collect();
        let (lo, hi) = (*distinct.first().unwrap(), *distinct.last().unwrap());
        assert!(
            distinct.len() > 100,
            "attempt {attempt}: only {} distinct waits, jitter collapsed",
            distinct.len()
        );
        assert!(
            hi - lo >= 1000,
            "attempt {attempt}: waits span only {lo}..={hi} ms"
        );
        // The window keeps its 25% width and sits inside the ceiling.
        assert!(
            lo >= 3750,
            "attempt {attempt}: {lo} ms is below the 25% window"
        );
        assert!(
            hi <= 5000,
            "attempt {attempt}: {hi} ms is above max_delay_ms 5000"
        );
    }
}

#[test]
fn jitter_below_the_cap_is_unchanged() {
    // 100 * 2^2 = 400 ms, far below the 5000 ms cap: wait in [400, 500).
    let config = RetryConfig::default();
    for wait in sample_ms(&config, 2) {
        assert!((400..500).contains(&wait), "attempt 2 waited {wait} ms");
    }
    // 1000 * 2^2 = 4000 ms; 4000 + 25% = 5000 still fits the cap: wait in [4000, 5000).
    let config = RetryConfig::new(10, 1000, 5000, 2.0);
    for wait in sample_ms(&config, 2) {
        assert!((4000..5000).contains(&wait), "attempt 2 waited {wait} ms");
    }
}

#[test]
fn no_jitter_progression_is_unchanged() {
    let ms = |config: &RetryConfig, attempts: u32| -> Vec<u64> {
        (0..attempts)
            .map(|a| config.delay_for_attempt(a).as_millis() as u64)
            .collect()
    };
    assert_eq!(
        ms(&RetryConfig::new(10, 1000, 5000, 2.0).no_jitter(), 6),
        [1000, 2000, 4000, 5000, 5000, 5000]
    );
    assert_eq!(
        ms(&RetryConfig::default().no_jitter(), 7),
        [100, 200, 400, 800, 1600, 3200, 5000]
    );
    assert_eq!(
        ms(&RetryConfig::fast().no_jitter(), 6),
        [50, 100, 200, 400, 800, 1000]
    );
    assert_eq!(
        ms(&RetryConfig::patient().no_jitter(), 4),
        [500, 750, 1125, 1687]
    );
}

#[test]
fn zero_cap_yields_zero_wait() {
    let config = RetryConfig::new(3, 100, 0, 2.0);
    for attempt in 0..5 {
        assert_eq!(config.delay_for_attempt(attempt), Duration::ZERO);
        assert_eq!(
            config.clone().no_jitter().delay_for_attempt(attempt),
            Duration::ZERO
        );
    }
}
