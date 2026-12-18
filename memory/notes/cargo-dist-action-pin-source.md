---
title: Keep release action pins synchronized with cargo-dist configuration
type: gotcha
scope: "{.github/workflows/release.yml,dist-workspace.toml}"
confidence: 0.99
sources: [104]
updated: 2026-12-18
---
`release.yml` action pins are generated from `[dist.github-action-commits]` in `dist-workspace.toml`, as the workflow header explicitly documents.
The configuration currently supplies full-SHA pins for checkout, upload-artifact, and download-artifact, matching their workflow uses.
When updating a release workflow action pin, mirror the change into that table in the same PR; editing only the workflow leaves regeneration able to restore the old pin.
This applies equally to automated dependency-update PRs; review both representations rather than treating the generated YAML as the sole source.
See [[cargo-dist-workflow-hand-edits]] for the separate hand edits that must survive regeneration.
