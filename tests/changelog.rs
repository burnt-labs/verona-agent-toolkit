//! The changelog must stay readable by cargo-dist, which copies the section for
//! the released version into the GitHub Release notes.
//!
//! When a version heading appears twice, `dist` drops the whole changelog
//! without an error and publishes the release with empty notes.

use std::collections::BTreeSet;

const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// Names in the `## [name]` headings, in file order.
fn headings() -> Vec<&'static str> {
    CHANGELOG
        .lines()
        .filter_map(|line| line.strip_prefix("## [")?.split(']').next())
        .collect()
}

#[test]
fn no_version_has_two_sections() {
    let mut seen = BTreeSet::new();
    let repeated: Vec<_> = headings()
        .into_iter()
        .filter(|h| !seen.insert(*h))
        .collect();
    assert!(
        repeated.is_empty(),
        "CHANGELOG.md has more than one section for {repeated:?}; merge them"
    );
}

#[test]
fn package_version_has_a_section() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        headings().contains(&version),
        "CHANGELOG.md has no `## [{version}]` section for the version in Cargo.toml"
    );
}
