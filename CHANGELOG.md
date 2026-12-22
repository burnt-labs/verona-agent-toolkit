# Changelog

All notable changes to the Verona Agent Toolkit will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.14.3](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.14.2...0.14.3) (2026-12-17)

The first published release since 0.14.1. The 0.14.2 tag never became a release: its build jobs waited for GitHub-hosted runners that the organization doesn't have. 0.14.3 ships the same code, so the fixes listed under 0.14.2 below are part of this release.


### CI

* **release:** build every target on runners the organization has. Linux builds run on Ubicloud's Ubuntu 22.04 images (same glibc floor as before), the Windows binary is cross-compiled on Linux with cargo-xwin, and both macOS binaries build on Apple Silicon.

## [0.14.2](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.14.1...0.14.2) (2026-12-12)


### Bug Fixes

* **retry:** keep jittered delay within max_delay_ms ([#97](https://github.com/burnt-labs/verona-agent-toolkit/issues/97)) ([efb7cd0](https://github.com/burnt-labs/verona-agent-toolkit/commit/efb7cd05b2c108da41a9429882f96db5ace67182))
* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 ([#101](https://github.com/burnt-labs/verona-agent-toolkit/issues/101)) ([e4698c2](https://github.com/burnt-labs/verona-agent-toolkit/commit/e4698c293c0eda0785244225505c8bf2fb78421a))
* **deps:** clear new cargo audit advisories ([#98](https://github.com/burnt-labs/verona-agent-toolkit/issues/98)) ([43d244f](https://github.com/burnt-labs/verona-agent-toolkit/commit/43d244f071e41a8467a6d8dfa968837a9e326e40))
* **deps:** resolve cargo audit vulnerabilities ([#96](https://github.com/burnt-labs/verona-agent-toolkit/issues/96)) ([1186cd9](https://github.com/burnt-labs/verona-agent-toolkit/commit/1186cd9bca508d84eb0e4c307272c45efd74f942))


### CI

* **release:** release from version tags, without release-please ([#100](https://github.com/burnt-labs/verona-agent-toolkit/issues/100)) ([7518caf](https://github.com/burnt-labs/verona-agent-toolkit/commit/7518caf23bc6fad85a0b85e33d8fbfb3b90b48ab))
* run Linux jobs on Ubicloud ([#95](https://github.com/burnt-labs/verona-agent-toolkit/issues/95)) ([c0fba6e](https://github.com/burnt-labs/verona-agent-toolkit/commit/c0fba6e168417b051512d44d5b877f0c2c67619e))

## [0.14.1](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.14.0...0.14.1) (2026-07-21)


### Chores

* **skills:** move skills SSOT to verona-dev-plugin ([#93](https://github.com/burnt-labs/verona-agent-toolkit/issues/93)) ([2f9709d](https://github.com/burnt-labs/verona-agent-toolkit/commit/2f9709d4fd63aebd2f943e4e121de1e7328b56c8))
* stop tracking GitNexus Claude skills ([#91](https://github.com/burnt-labs/verona-agent-toolkit/issues/91)) ([665aaab](https://github.com/burnt-labs/verona-agent-toolkit/commit/665aaab621b9f0eb3ec4fd4bd31a417d9a80c036))

## [0.14.0](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.13.1...0.14.0) (2026-07-16)


### Features

* **api:** add sync-from-treasury and harden client SSOT requests ([30b4ad4](https://github.com/burnt-labs/verona-agent-toolkit/commit/30b4ad4f56a479891ee60495ee9ab0fa81aa255d))
* **cli:** treasury SSOT for oauth2 client create/update + sync ([2c14dc0](https://github.com/burnt-labs/verona-agent-toolkit/commit/2c14dc00d1f7d70cf1946f8e0adc0fb0e767ddee))
* **oauth2:** adapt toolkit to API 0.1.0 client treasury SSOT (ENG-1880) ([27938f3](https://github.com/burnt-labs/verona-agent-toolkit/commit/27938f390a85ebe7c25e3a4d5967c46626c3dcbd))


### Bug Fixes

* **deps:** bump crossbeam-epoch and quinn-proto for cargo audit ([3a39098](https://github.com/burnt-labs/verona-agent-toolkit/commit/3a390987274dcba818e21524e1cbdbb9371fdfa1))
* **harness:** move SPECS_DIR to .mstar/specs/ ([#90](https://github.com/burnt-labs/verona-agent-toolkit/issues/90)) ([036df5b](https://github.com/burnt-labs/verona-agent-toolkit/commit/036df5b0abab47eb5fa412ced8ad09a93be22a08))
* **oauth2:** address Copilot review on exit codes and sync script ([615c915](https://github.com/burnt-labs/verona-agent-toolkit/commit/615c91516d661751d4b16bebe6e47951aede8eac))
* **oauth2:** address QC warnings for SSOT docs and error hints ([36c2de6](https://github.com/burnt-labs/verona-agent-toolkit/commit/36c2de62f0f87477d2e00fca6bbbc34fccff7ba4))


### Documentation

* **cli:** document oauth2 client treasury SSOT and sync ([7d78344](https://github.com/burnt-labs/verona-agent-toolkit/commit/7d78344da4c8329f5708a19cf9186f9972f4b2fb))
* **iteration:** lock eng-1880 oauth2 0.1.0 client SSOT adapt ([1167507](https://github.com/burnt-labs/verona-agent-toolkit/commit/11675070dd4a414a67f81afae163e6545cd397d1))
* **skill:** align oauth2 client + treasury with API 0.1.0 SSOT ([a20a23d](https://github.com/burnt-labs/verona-agent-toolkit/commit/a20a23df4643da55a2a3970131b4c1aa7dd794bc))


### Tests

* **cli:** cover oauth2 client warn+discard stderr and flag strip ([e0f976a](https://github.com/burnt-labs/verona-agent-toolkit/commit/e0f976a28a96e994f59da8a4df1d21ae9f8cee39))


### Chores

* **iteration:** close eng-1880-oauth2-010-adapt — compound round, roadmap update ([fc2f087](https://github.com/burnt-labs/verona-agent-toolkit/commit/fc2f087207fe17e1359a10a75e8ed85271cbcbab))
* **mstar:** mark eng-1880-oauth2-010-adapt plan Done after QA Accept ([d0479e5](https://github.com/burnt-labs/verona-agent-toolkit/commit/d0479e5356269a2186ed8756875274eb3b424d12))
* **mstar:** register QC residuals for eng-1880 oauth2 adapt ([1e39b8d](https://github.com/burnt-labs/verona-agent-toolkit/commit/1e39b8d6f13ae693f91e34bd10f72987c73fb941))

## [0.13.1](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.13.0...0.13.1) (2026-06-18)


### Bug Fixes

* **ci:** place OAuth step shell after run for cargo-dist sync ([#86](https://github.com/burnt-labs/verona-agent-toolkit/issues/86)) ([1299428](https://github.com/burnt-labs/verona-agent-toolkit/commit/1299428541eb9bd0915add4d65e66cf9b3c1ea26))
* **ci:** run OAuth env export on bash for Windows release builds ([#84](https://github.com/burnt-labs/verona-agent-toolkit/issues/84)) ([a33516a](https://github.com/burnt-labs/verona-agent-toolkit/commit/a33516a80d96bcf85e44e604071b21b051824e00))

## [0.13.0](https://github.com/burnt-labs/verona-agent-toolkit/compare/0.12.1...0.13.0) (2026-06-17)


### Features

* **cli:** rebrand Rust core to verona-toolkit ([3c4c2d9](https://github.com/burnt-labs/verona-agent-toolkit/commit/3c4c2d9b55a7fdf8c92136c55afe7db71ccee676))
* rebrand Xion Agent Toolkit to Verona ([#81](https://github.com/burnt-labs/verona-agent-toolkit/issues/81)) ([e443266](https://github.com/burnt-labs/verona-agent-toolkit/commit/e4432664819553fede286c2f6e8f6996ef10a851))
* **skill:** rename bundled skills to verona-* ([01c2b79](https://github.com/burnt-labs/verona-agent-toolkit/commit/01c2b79a14ecf076b88966b384837de6206cdae7))


### Bug Fixes

* **ci:** address PR review — OAuth fallback and E2E null handling ([086020e](https://github.com/burnt-labs/verona-agent-toolkit/commit/086020e5a28c17f68a60e0542ace97835d0a9d76))
* **ci:** sync release.yml with dist build-setup template ([5b9d2d1](https://github.com/burnt-labs/verona-agent-toolkit/commit/5b9d2d1904d60502f8ee7551734bdce181565c1c))
* **rebrand:** align CI and E2E with VERONA_* post-merge ([5874169](https://github.com/burnt-labs/verona-agent-toolkit/commit/5874169b734eb902b61d95b4c460099ed0191586))
* **rebrand:** align CI and E2E with VERONA_* post-merge ([603c26c](https://github.com/burnt-labs/verona-agent-toolkit/commit/603c26cc69daf7a4e499cdd65c87a432f96b2b43))
* **rebrand:** resolve QC residuals R1-R6 ([6bd48fa](https://github.com/burnt-labs/verona-agent-toolkit/commit/6bd48fab04b44ee05ee19913ad57c132caedb6fb))


### Documentation

* **harness:** fix stale Xion product refs in feature-roadmap ([995b6d3](https://github.com/burnt-labs/verona-agent-toolkit/commit/995b6d30dfb92a05aaf3b6700aa4f58b60f4c78e))
* **harness:** mark verona-rebrand InReview at PR-ready gate ([c6d93a8](https://github.com/burnt-labs/verona-agent-toolkit/commit/c6d93a86a8e53624c69c052a00a419bac87ac83f))
* **harness:** mark verona-rebrand plan Done ([c4fdbf2](https://github.com/burnt-labs/verona-agent-toolkit/commit/c4fdbf23a37a3b8169b2ad3aed3f7206033c4647))
* **harness:** simplify status.json to standard schema ([8a62521](https://github.com/burnt-labs/verona-agent-toolkit/commit/8a62521f209ca41a8b0b874bcc67973541f0b495))
* **harness:** skip standing CI grep gate for rebrand audit ([6af80cc](https://github.com/burnt-labs/verona-agent-toolkit/commit/6af80ccb42e8d6da8ddbfc2f3e933cdda0828913))
* **plan:** register Verona rebrand harness artifacts ([ba13f39](https://github.com/burnt-labs/verona-agent-toolkit/commit/ba13f39bf89ff635c66ac5048c5a2ba2b5c4ad8f))
* **qa:** verify verona-rebrand on rebranding branch ([cab50cb](https://github.com/burnt-labs/verona-agent-toolkit/commit/cab50cbde79df4b53dc9c0b859385626ab348767))
* **qc:** complete verona-rebrand tri-review and PM consolidation ([6ff9f55](https://github.com/burnt-labs/verona-agent-toolkit/commit/6ff9f55a788d50810ff408f70229db3fb886a092))
* **qc:** verona-rebrand qc1 architecture review ([c2c5f90](https://github.com/burnt-labs/verona-agent-toolkit/commit/c2c5f90a7e739bc13749bde5ed399e3f5dacb1cc))
* **qc:** verona-rebrand qc3 performance and reliability review ([347b7be](https://github.com/burnt-labs/verona-agent-toolkit/commit/347b7be06d78126809d5c2a480e65c89a817e57d))
* rebrand user-facing documentation to Verona ([623552f](https://github.com/burnt-labs/verona-agent-toolkit/commit/623552fd8f8e1cb0d20a2dc8d33399630eb6d983))


### Tests

* update e2e and migration tests for verona rebrand ([be6a641](https://github.com/burnt-labs/verona-agent-toolkit/commit/be6a641dbe994f890c551636d2aa36eb355b9587))


### Chores

* **ci:** rebrand workflows and env example to verona-toolkit ([29a3889](https://github.com/burnt-labs/verona-agent-toolkit/commit/29a38899875320417fd11adcd30c43fdc34c53db))
* **gitnexus:** add code intelligence skills and AGENTS section ([1b3e84b](https://github.com/burnt-labs/verona-agent-toolkit/commit/1b3e84bb54801b70eaee4b4b18124efc02366135))
* remove empty logs/ and scripts/ .gitkeep placeholders ([24b5f2a](https://github.com/burnt-labs/verona-agent-toolkit/commit/24b5f2af8251bb252549a50f477efd60fb31c84b))
* remove transitional CI symlink and fix remaining product references ([df625a9](https://github.com/burnt-labs/verona-agent-toolkit/commit/df625a9cf9c9c253bc6f5807f81984ed378f1b4e))

## [Unreleased]

### Breaking Changes

* **Product rename:** Xion Agent Toolkit is now **Verona Agent Toolkit**. The CLI binary is `verona-toolkit` (no `xion-toolkit` alias).
* **Config directory:** Credentials and config now live under `~/.verona-toolkit/`. On first run, an existing `~/.xion-toolkit/` directory is migrated automatically.
* **Environment variables:** Primary names are `VERONA_*` (e.g. `VERONA_CI_ENCRYPTION_KEY`, `VERONA_NETWORK_OVERRIDE`). Legacy `XION_*` names are accepted with a deprecation warning for one release.
* **Skills:** Bundled skill folders renamed to `verona-*`. Reinstall with `npx skills add burnt-labs/verona-agent-toolkit -g`.
* **Repository:** GitHub repo will be renamed to `burnt-labs/verona-agent-toolkit` after merge.

Chain identifiers are unchanged: `xion1` addresses, `uxion` denom, `xion-testnet-2` chain ID, OAuth `xion:*` scopes, and `xiond` CLI.

## [0.12.1](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.12.0...0.12.1) (2026-06-03)


### Bug Fixes

* **skill:** address Copilot review on frontmatter validator ([da0f035](https://github.com/burnt-labs/xion-agent-toolkit/commit/da0f0357b9f4893c4b76a915cfa9f869e60c8011))
* **skill:** address PR review for frontmatter validation ([1a0f30b](https://github.com/burnt-labs/xion-agent-toolkit/commit/1a0f30bae6fbf5e7b359b15a9585530620f2d25c))
* **skill:** Codex frontmatter and installable skill script layout ([#78](https://github.com/burnt-labs/xion-agent-toolkit/issues/78)) ([a31c359](https://github.com/burnt-labs/xion-agent-toolkit/commit/a31c359d820f4807de5dbe49f2f25f697a43b383))
* **skill:** shorten descriptions for Codex loader (≤1024 chars) ([ebfca30](https://github.com/burnt-labs/xion-agent-toolkit/commit/ebfca30e683e297f9204c3090781b96cffda3d05))
* **skill:** validate frontmatter with Rust binary instead of Ruby ([e99cd3d](https://github.com/burnt-labs/xion-agent-toolkit/commit/e99cd3d8ce0ffb915af9995b1b0cc65113adb6d1))


### Refactoring

* **skill:** colocate shared scripts under skill packages ([d19655f](https://github.com/burnt-labs/xion-agent-toolkit/commit/d19655f917cf8af278a4861309211ce04d54c4df))
* **skill:** wire colocated scripts for installed skill layout ([25dfa42](https://github.com/burnt-labs/xion-agent-toolkit/commit/25dfa421dc6e93979636ffbdacfbec78d860e422))


### Documentation

* **harness:** migrate harness to .mstar and split agent guides ([3d14800](https://github.com/burnt-labs/xion-agent-toolkit/commit/3d14800008704092f951cbb644d496a00168894c))
* **harness:** migrate harness to .mstar layout ([485e995](https://github.com/burnt-labs/xion-agent-toolkit/commit/485e995ace11d8db15b1ff46af1480ceb7b12a6d))


### Tests

* **skill:** require cargo in frontmatter test wrapper ([da01e7e](https://github.com/burnt-labs/xion-agent-toolkit/commit/da01e7e6756899ebaa67cfdec75a9f38523972b4))

## [0.12.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.11.0...0.12.0) (2026-05-22)


### Features

* **cli:** enable mainnet and remove XION_MAINNET_DISABLED gate ([56e8f9a](https://github.com/burnt-labs/xion-agent-toolkit/commit/56e8f9a9e58b5495d9505b9257900edb73be4480))
* **cli:** enable mainnet support ([#75](https://github.com/burnt-labs/xion-agent-toolkit/issues/75)) ([ea1c785](https://github.com/burnt-labs/xion-agent-toolkit/commit/ea1c78508fe1582ba556dfd9976cf87c324a0192))


### Bug Fixes

* **cli:** address PR review feedback and rustls-webpki audit ([16fe420](https://github.com/burnt-labs/xion-agent-toolkit/commit/16fe420bc0555b93d7b748f5dc7d1b81f06f84ad))


### Documentation

* **readme:** move Global CLI Options after Quick Start ([#73](https://github.com/burnt-labs/xion-agent-toolkit/issues/73)) ([e82694b](https://github.com/burnt-labs/xion-agent-toolkit/commit/e82694b51e576e07669b736fb9391e939f648668))
* **readme:** refresh feature overview and quick start ([74ef9c4](https://github.com/burnt-labs/xion-agent-toolkit/commit/74ef9c410f67eddac70941d63587196f250b7353))


### Tests

* **config:** ensure set-network mainnet validates before persist ([0b8dc29](https://github.com/burnt-labs/xion-agent-toolkit/commit/0b8dc2966651580ded6e6e783e222ed0fdc44c5b))


### Chores

* **deps:** resolve Dependabot alerts and upgrade rand to 0.9 ([bfce14b](https://github.com/burnt-labs/xion-agent-toolkit/commit/bfce14bb2dd200586ce9efcb99bc965b144567ed))
* **deps:** resolve Dependabot alerts and upgrade rand to 0.9 ([9a6d6a7](https://github.com/burnt-labs/xion-agent-toolkit/commit/9a6d6a75982b31eebeac7eed0045131c42006f9e))

## [0.11.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.10.1...0.11.0) (2026-04-03)


### Features

* **auth:** include scope in authentication response ([6877608](https://github.com/burnt-labs/xion-agent-toolkit/commit/68776088ec9e28b1e14ae1af928b74de6f64ac48))


### Bug Fixes

* **cli:** add scope field to auth status output ([abb4c75](https://github.com/burnt-labs/xion-agent-toolkit/commit/abb4c75e57778af1074612e2554a923e13df7c93))
* **cli:** improve EOAUTHCLIENT008 hint for server-rejected tokens ([62be18c](https://github.com/burnt-labs/xion-agent-toolkit/commit/62be18ca6151cab1b163d6b543be15fe01282b3d))
* **docs:** align with backend ([c52815b](https://github.com/burnt-labs/xion-agent-toolkit/commit/c52815bce2c5e8156591846d02a0d9d6bef05aec))


### Refactoring

* **treasury:** split api_client.rs into 8 modules ([76f8ca2](https://github.com/burnt-labs/xion-agent-toolkit/commit/76f8ca2e07b4e8a3251bdadf23a3b3e978ebbc36))


### Documentation

* **plans:** add Phase 4 maintenance & optimization plan ([e64515e](https://github.com/burnt-labs/xion-agent-toolkit/commit/e64515e2609012762fca40aad15128897d560c21))
* **plans:** mark Phase 4 as Done ([10e368e](https://github.com/burnt-labs/xion-agent-toolkit/commit/10e368e23a3875c0aee3f5ff38fd6db8cc3f7bfe))
* **plans:** mark Task 2 as Done with QC approval ([479cef6](https://github.com/burnt-labs/xion-agent-toolkit/commit/479cef610eab4955445a2aaad679cf0eab10cafe))
* **plans:** mark Task 3 and Task 4 as Done ([6b78591](https://github.com/burnt-labs/xion-agent-toolkit/commit/6b785914750f646e7beac2b5866718e97718409a))
* **plans:** update Task 4 status to InReview after TODO cleanup ([daad043](https://github.com/burnt-labs/xion-agent-toolkit/commit/daad043f1a2b34343a55b62584291acba50f906d))
* **readme:** restructure as human-facing landing page ([29fbbbb](https://github.com/burnt-labs/xion-agent-toolkit/commit/29fbbbbafe9ce9a3cf284f281038ea375433245e))
* **roadmap:** update Phase 4 status to Done ([de797ae](https://github.com/burnt-labs/xion-agent-toolkit/commit/de797aeba82a44a07e3525fa16e79bc086f8fd17))


### Tests

* **treasury:** add 64 tests to reach 612 total ([8e23153](https://github.com/burnt-labs/xion-agent-toolkit/commit/8e23153cd8ab48eb0d5aee557b2b769ccbaee484))

## [0.10.1](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.10.0...0.10.1) (2026-04-02)


### Bug Fixes

* **docs:** full sync — README, cli-reference, quick-reference, skills-guide, error-codes ([ee8678c](https://github.com/burnt-labs/xion-agent-toolkit/commit/ee8678cc785205f97c47fb961aadc6bca274e0ec))


### Documentation

* fix wrong flags, add missing commands across all docs ([5ce92bf](https://github.com/burnt-labs/xion-agent-toolkit/commit/5ce92bf66d07053c94eaacc63d807b324f1ae97f))
* remove elvish from shell completion docs ([abfdd27](https://github.com/burnt-labs/xion-agent-toolkit/commit/abfdd27155cf52b67c6db4a46cac68d2b7819667))
* sync README with CLI implementation ([ff574ba](https://github.com/burnt-labs/xion-agent-toolkit/commit/ff574ba618e74d57363f5d6abb20aa2fdaa9b65b))

## [0.10.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.9.4...0.10.0) (2026-04-02)


### Features

* **auth:** add local scope validation for MGR API calls ([ab5d87f](https://github.com/burnt-labs/xion-agent-toolkit/commit/ab5d87f7508609d68ff56d0843ec5ec3ad2a57fb))
* **auth:** add OAuth2 scopes and --dev-mode flag to login ([bd0ea92](https://github.com/burnt-labs/xion-agent-toolkit/commit/bd0ea92e8e1ae48e9d33961c4824f742012b3ac1))
* **cli:** add dialoguer dependency, --no-interactive flag, and interactive prompt module ([3a021a2](https://github.com/burnt-labs/xion-agent-toolkit/commit/3a021a2dd0090265368e47efbfc88608ed56e81f))
* **cli:** interactive fallback for missing required arguments ([95f5adf](https://github.com/burnt-labs/xion-agent-toolkit/commit/95f5adfce0b5d0afd879967a468025d3e755f36f))
* **cli:** interactive mode for missing arguments + oauth2 client rotate-secret ([1cb8107](https://github.com/burnt-labs/xion-agent-toolkit/commit/1cb8107adbf423dbd69ae7c9ecdd365fb3edacfe))
* **oauth2:** add OAuth2 client management CLI commands with safety guardrails ([2a2de4f](https://github.com/burnt-labs/xion-agent-toolkit/commit/2a2de4ff89ba77b27c971b5a3ea4fe68d7d5a2d0))
* **oauth2:** add rotate-secret command for confidential clients ([63202a1](https://github.com/burnt-labs/xion-agent-toolkit/commit/63202a1bb34463b9aa0639324caec22747f82028))


### Bug Fixes

* **build:** reorder parameters in mainnet config generation for consistency ([b82be5d](https://github.com/burnt-labs/xion-agent-toolkit/commit/b82be5d3cfa8bafce17852c5b1aeeea597e0fa39))
* **cli:** address QC review findings for interactive mode ([dfe928d](https://github.com/burnt-labs/xion-agent-toolkit/commit/dfe928ddd0b0ef1f486e921b3be9d9926ac0ce67))
* **cli:** correct prompt types for UUID args (client_id, manager-id) ([370301e](https://github.com/burnt-labs/xion-agent-toolkit/commit/370301eeca6043dd20749d178c5045d4cf152255))
* **cli:** remove -N short flag to avoid conflict with treasury create --name ([f2a497c](https://github.com/burnt-labs/xion-agent-toolkit/commit/f2a497c0e139b6aacb163bf378d1a5fdf8bd07bb))


### Refactoring

* **cli:** apply QC residual findings (RF-1/4/5/6/7/9/10) ([865b3c9](https://github.com/burnt-labs/xion-agent-toolkit/commit/865b3c9ef1de106548f48f6ee302f45ec189fb49))
* **cli:** bech32 address validation + prompt validator unit tests (RF-2, RF-8) ([46eb262](https://github.com/burnt-labs/xion-agent-toolkit/commit/46eb262be75140c3c37fe3ec3eef9bcffbf26f34))
* **cli:** improve missing argument extraction and prompt functions ([4699332](https://github.com/burnt-labs/xion-agent-toolkit/commit/46993321fd9ecc172ff67ba74d9cb09c21b76dc5))


### Documentation

* add --dev-mode flag and OAuth2 scope documentation ([b6898b0](https://github.com/burnt-labs/xion-agent-toolkit/commit/b6898b0f9ebe9a37c1affa9cf57758723993d6b1))
* **auth:** document local scope validation behavior for MGR API ([3a6831a](https://github.com/burnt-labs/xion-agent-toolkit/commit/3a6831ad9cf32e8062b9085392281bacf61ff624))
* **cli:** document interactive mode and --no-interactive flag ([fd778d6](https://github.com/burnt-labs/xion-agent-toolkit/commit/fd778d6d674e4b006872dea16e5e49d2d3e6fadb))
* **cli:** update prompt validation table to reflect bech32 address check ([fb408a2](https://github.com/burnt-labs/xion-agent-toolkit/commit/fb408a2ae3d801f741d44e198762971174ad1d53))
* **oauth2:** add rotate-secret to CLI reference, skill, and script ([03a3bfb](https://github.com/burnt-labs/xion-agent-toolkit/commit/03a3bfb72bd66b364b497077b457192a65993350))
* **plans:** add local scope validation plan and status update ([221d2db](https://github.com/burnt-labs/xion-agent-toolkit/commit/221d2dbe458e3ec9f21bf74fa93cf2210274f3ba))
* **plans:** update feature roadmap and status.json with completed tasks ([856b0ff](https://github.com/burnt-labs/xion-agent-toolkit/commit/856b0ff714fe15b01dc6bf95b991c0f0f410dc98))
* **plan:** Update interactive-cli checklist for Task 1+2 completion ([5c58286](https://github.com/burnt-labs/xion-agent-toolkit/commit/5c582866552d3d3fd6136837696cddc87ac564d6))
* **plan:** update interactive-cli plan with QC review results ([c3adc0c](https://github.com/burnt-labs/xion-agent-toolkit/commit/c3adc0c6307f92e8187186319039d1bb4b1458fa))
* **skill:** add --no-interactive to all skill script invocations ([1c5077a](https://github.com/burnt-labs/xion-agent-toolkit/commit/1c5077a5503e4c54cc561d87e7597ca94f3d4666))


### Tests

* **cli:** add unit tests for multi-arg extraction, document E2E Batch 2+3 results ([b92ab9c](https://github.com/burnt-labs/xion-agent-toolkit/commit/b92ab9c09c31f1a1c9bc59cd0cdedc13da4f749b))


### Chores

* **plans:** archive all completed plans, clean up status.json ([ca24333](https://github.com/burnt-labs/xion-agent-toolkit/commit/ca24333c884e6fc56fc952cf4b959de95bdb30fb))
* **plans:** mark RF-2 and RF-8 as resolved in status.json ([ebf431d](https://github.com/burnt-labs/xion-agent-toolkit/commit/ebf431dc9fea178f11644e45a0fc7d547956542e))

## [0.9.4](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.9.3...0.9.4) (2026-03-26)


### Bug Fixes

* **ci:** avoid GitHub search index latency when finding release PR ([9d44e7a](https://github.com/burnt-labs/xion-agent-toolkit/commit/9d44e7a54ab8eccd26ddaf331650e93070a6324c))
* **ci:** avoid GitHub search index latency when finding release PR ([#61](https://github.com/burnt-labs/xion-agent-toolkit/issues/61)) ([284ae80](https://github.com/burnt-labs/xion-agent-toolkit/commit/284ae80b1236d2b4fb0d0358a0486d04250515e5))

## [0.9.3](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.9.2...0.9.3) (2026-03-26)


### Bug Fixes

* **ci:** add skip-github-release to prevent duplicate release creation ([957aed2](https://github.com/burnt-labs/xion-agent-toolkit/commit/957aed2525ca5ed30af7f29877f24d2bfd89008d))
* **ci:** add skip-github-release to prevent duplicate release creation ([0988c74](https://github.com/burnt-labs/xion-agent-toolkit/commit/0988c74994a9d968c678a2ba694f415ee9b09a3b))
* **ci:** correctly parse CHANGELOG.md version format ([17aa84f](https://github.com/burnt-labs/xion-agent-toolkit/commit/17aa84fe7f74ada53746412b65135ba1f4a1d292))
* **ci:** create draft release in trigger-dist when release-please is skipped ([c683d0a](https://github.com/burnt-labs/xion-agent-toolkit/commit/c683d0a962976c8ca153e79cb1353de33a159384))
* **ci:** create draft release in trigger-dist when release-please is skipped ([cba6aae](https://github.com/burnt-labs/xion-agent-toolkit/commit/cba6aae97b5189625f82b0a1d4ea518f99349400))
* **ci:** improve idempotency for draft release creation ([8b9a99d](https://github.com/burnt-labs/xion-agent-toolkit/commit/8b9a99dcf92f5fc616b9a36b6327b5a44cdea49d))
* **ci:** update release PR labels when using skip-github-release ([4a52642](https://github.com/burnt-labs/xion-agent-toolkit/commit/4a5264279d144b25f4999db6d0b67c7316d8d0bc))
* **ci:** update release PR labels when using skip-github-release ([015ec8b](https://github.com/burnt-labs/xion-agent-toolkit/commit/015ec8b16e72565dca1bf5c4901b16fa71bf6a35))
* **ci:** upgrade actions/checkout to v6 in ci.yml ([41e53a7](https://github.com/burnt-labs/xion-agent-toolkit/commit/41e53a7208cbb6ead841cd8d563469657e466bbd))

## [0.9.2](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.9.1...0.9.2) (2026-03-24)


### Bug Fixes

* **docs:** prioritize curl installer over build-from-source in installation guides ([#55](https://github.com/burnt-labs/xion-agent-toolkit/issues/55)) ([6c77a39](https://github.com/burnt-labs/xion-agent-toolkit/commit/6c77a396d066b20d216d9ae4b2be1e02b96feb06))

## [0.9.1](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.9.0...0.9.1) (2026-03-20)


### Bug Fixes

* **ci:** classify release commits by semver line for release-please skip ([#52](https://github.com/burnt-labs/xion-agent-toolkit/issues/52)) ([af5b2b5](https://github.com/burnt-labs/xion-agent-toolkit/commit/af5b2b534f8492769162e7cd39759a8de33f6c64))
* **ci:** release-please trigger-dist for merge/squash commits; revert 0.9.1 release merge ([#51](https://github.com/burnt-labs/xion-agent-toolkit/issues/51)) ([6145e8e](https://github.com/burnt-labs/xion-agent-toolkit/commit/6145e8eb77bb58f6bf4246e10822aa737cfbfe12))
* **security:** harden skills against command injection vulnerabilities ([e95b195](https://github.com/burnt-labs/xion-agent-toolkit/commit/e95b1959d8abe0669f617dac216fdf649cfef5c1))
* **security:** harden skills against common vulnerabilities ([e4cdfc0](https://github.com/burnt-labs/xion-agent-toolkit/commit/e4cdfc0e032da122369ad32c0bd789a56e783af7))
* **skills:** complete security hardening for all remaining scripts ([ebc0c33](https://github.com/burnt-labs/xion-agent-toolkit/commit/ebc0c330adbb940310da108a439a1465837946e1))
* **skills:** correct security-utils path and CLI args in fund/withdraw scripts ([b693f53](https://github.com/burnt-labs/xion-agent-toolkit/commit/b693f532d7808bb9176899ae15a0a36b1fb01350))


### Chores

* **main:** release 0.9.1 ([3a2373d](https://github.com/burnt-labs/xion-agent-toolkit/commit/3a2373df57e147ce362fb4d5c70e7c6254f71dff))

## [0.9.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.8.3...0.9.0) (2026-03-19)


### Features

* **cli:** add mainnet disable switch ([5ebdf41](https://github.com/burnt-labs/xion-agent-toolkit/commit/5ebdf419fa577fc6ec48d6eb54da73912a6c971b))
* **skills:** batch quality review and fix all P0/P1 issues ([62868e3](https://github.com/burnt-labs/xion-agent-toolkit/commit/62868e33ed3f614c6483ff29c0220eeb7a7d9296))
* **skills:** optimize skills with design patterns ([#46](https://github.com/burnt-labs/xion-agent-toolkit/issues/46)) ([63810ad](https://github.com/burnt-labs/xion-agent-toolkit/commit/63810ad30c5387e1481edc3d9ff35ca79710aee7))
* **skills:** optimize skills with design patterns and add --force flag ([a28a915](https://github.com/burnt-labs/xion-agent-toolkit/commit/a28a915eaa391cc6116ba7627da728bfcb1949fd))
* **skills:** skill-creator iteration on xion-oauth2 ([7bcf3c5](https://github.com/burnt-labs/xion-agent-toolkit/commit/7bcf3c51b5a5d81ffa12c6e1a42167a99d6d7320))
* **skills:** skill-creator iteration on xion-treasury and xion-asset ([3677e58](https://github.com/burnt-labs/xion-agent-toolkit/commit/3677e580bc7f412c6ef2c55e256f65c50d994b75))


### Bug Fixes

* **skills/xion-toolkit-init:** correct upgrade docs ([7b99947](https://github.com/burnt-labs/xion-agent-toolkit/commit/7b999476087e8afd0b78c14412c0752abea9c32c))


### Documentation

* **plans:** update with skill-creator iteration results ([d893072](https://github.com/burnt-labs/xion-agent-toolkit/commit/d8930726cd5a5754962bf0f55ea9eea6e817f1bc))


### Chores

* **plans:** move plans folder ([9ae6e01](https://github.com/burnt-labs/xion-agent-toolkit/commit/9ae6e016bc78d2898096ab212ebbded6818cbcbb))
* **plans:** update paths to plans directory and related files ([f649312](https://github.com/burnt-labs/xion-agent-toolkit/commit/f6493125edfde5c52ca1feabeadd076dd923a3e3))

## [0.8.3](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.8.2...0.8.3) (2026-03-18)


### Bug Fixes

* **ci:** guard trigger-dist against bot-only release ([#41](https://github.com/burnt-labs/xion-agent-toolkit/issues/41)) ([b8f6b68](https://github.com/burnt-labs/xion-agent-toolkit/commit/b8f6b68056a0084224344e87e17b5e076bb2c6e5))
* **ci:** parse release tag from first line ([#43](https://github.com/burnt-labs/xion-agent-toolkit/issues/43)) ([1eae5d6](https://github.com/burnt-labs/xion-agent-toolkit/commit/1eae5d623aa7eab272e9db33ec6ebe89420aa7e1))


### Chores

* **main:** release 0.8.3 ([#42](https://github.com/burnt-labs/xion-agent-toolkit/issues/42)) ([d2123e0](https://github.com/burnt-labs/xion-agent-toolkit/commit/d2123e0d7e95ecffbc4fc13b6497b0e64810d35b))

## [0.8.2](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.8.1...0.8.2) (2026-03-18)


### Bug Fixes

* **ci:** fix release-please workflow errors ([#36](https://github.com/burnt-labs/xion-agent-toolkit/issues/36)) ([9efc27f](https://github.com/burnt-labs/xion-agent-toolkit/commit/9efc27f3247371bc7921523bb99eb41e1697f8de))
* **ci:** quote if expression to fix YAML parsing ([ea09b4d](https://github.com/burnt-labs/xion-agent-toolkit/commit/ea09b4d230bd201fd23d12748c2a611542cc940b))
* **ci:** quote if expression to fix YAML parsing ([5752b40](https://github.com/burnt-labs/xion-agent-toolkit/commit/5752b40ad68d0532970f81eb78da0b81910f62bd))
* release workflow and CI improvements ([1e9aad1](https://github.com/burnt-labs/xion-agent-toolkit/commit/1e9aad15d8401229edd9f34872073458c3811315))
* **release:** downgrade version to 0.8.1 in manifest and configuration files ([#38](https://github.com/burnt-labs/xion-agent-toolkit/issues/38)) ([851107b](https://github.com/burnt-labs/xion-agent-toolkit/commit/851107b41dc3526b8aaebcb32d596cb076caad85))
* **release:** manually create git tag when draft:true ([#34](https://github.com/burnt-labs/xion-agent-toolkit/issues/34)) ([5ffc915](https://github.com/burnt-labs/xion-agent-toolkit/commit/5ffc9158a2108bac5adddd3d53b083f1fb5e7194))
* **release:** set draft=true to support immutable releases ([8556889](https://github.com/burnt-labs/xion-agent-toolkit/commit/855688923cd9b38decf6a2efb2b049068d23a357))


### Chores

* **ci:** skip CI for release-please automated commits ([a8c5ddf](https://github.com/burnt-labs/xion-agent-toolkit/commit/a8c5ddfd0beac3005724c082aa4eb46c7d6fa110))
* **main:** release 0.8.2 ([#31](https://github.com/burnt-labs/xion-agent-toolkit/issues/31)) ([e7cbf59](https://github.com/burnt-labs/xion-agent-toolkit/commit/e7cbf59a63a45e7d5d0f5d512da81a16bbac6fcd))

## [0.8.2](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.8.1...0.8.2) (2026-03-18)


### Bug Fixes

* **ci:** quote if expression to fix YAML parsing ([ea09b4d](https://github.com/burnt-labs/xion-agent-toolkit/commit/ea09b4d230bd201fd23d12748c2a611542cc940b))
* **ci:** quote if expression to fix YAML parsing ([5752b40](https://github.com/burnt-labs/xion-agent-toolkit/commit/5752b40ad68d0532970f81eb78da0b81910f62bd))
* release workflow and CI improvements ([1e9aad1](https://github.com/burnt-labs/xion-agent-toolkit/commit/1e9aad15d8401229edd9f34872073458c3811315))
* **release:** set draft=true to support immutable releases ([8556889](https://github.com/burnt-labs/xion-agent-toolkit/commit/855688923cd9b38decf6a2efb2b049068d23a357))


### Chores

* **ci:** skip CI for release-please automated commits ([a8c5ddf](https://github.com/burnt-labs/xion-agent-toolkit/commit/a8c5ddfd0beac3005724c082aa4eb46c7d6fa110))

## [0.8.1](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.8.0...0.8.1) (2026-03-18)


### Bug Fixes

* add faucet command and REST API URL fix ([d52ea11](https://github.com/burnt-labs/xion-agent-toolkit/commit/d52ea116956d94d626480645452b4e195f1a250e))
* **api:** handle both base64 and direct JSON responses in query_contract_smart ([34666a0](https://github.com/burnt-labs/xion-agent-toolkit/commit/34666a0f4d56943cb6c72c64a180294a192d9bfe))
* **network:** add separate rest_url for chain queries ([7c2f228](https://github.com/burnt-labs/xion-agent-toolkit/commit/7c2f228179d209abdc99aa875af02811098bc346))
* **tx:** Fix `tx wait` ([e512541](https://github.com/burnt-labs/xion-agent-toolkit/commit/e51254176c23e3cc5ff1596337d72203e7c1128a))
* **tx:** use correct Cosmos SDK REST API endpoint for tx wait ([2d81ce2](https://github.com/burnt-labs/xion-agent-toolkit/commit/2d81ce2d8ce901add741a47bac185b375f1c14fe))


### Documentation

* **faucet:** add faucet command documentation ([2670c09](https://github.com/burnt-labs/xion-agent-toolkit/commit/2670c09af29b41e67d13ce58ce449cf4836e9160))
* **network:** document rpc_url as reserved, add rest_url to config show ([ab220ba](https://github.com/burnt-labs/xion-agent-toolkit/commit/ab220ba82adb5d3b7f0899d687d7e542dc91bf1d))


### Chores

* **template:** remove cw-template subproject reference ([c92b009](https://github.com/burnt-labs/xion-agent-toolkit/commit/c92b009e7b93c0191c64e570d8f8008ec82de976))

## [0.8.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.7.0...0.8.0) (2026-03-17)


### Features

* **cli:** add --install flag for shell completion auto-installation ([c569813](https://github.com/burnt-labs/xion-agent-toolkit/commit/c56981339754871f3e30b7e76abb89a6d369469a))
* **cli:** add CI/CD integration output formats ([559c48f](https://github.com/burnt-labs/xion-agent-toolkit/commit/559c48f7bd7d3f2e36ff84cd78d86faad40c56bd))
* **cli:** add shell completion support ([98cef04](https://github.com/burnt-labs/xion-agent-toolkit/commit/98cef046bd820c8814cd46a3ac1841fb5c62e726))
* **cli:** add shell completion support with --install flag ([9edbb94](https://github.com/burnt-labs/xion-agent-toolkit/commit/9edbb948ab9cbdab9d44cb4e7513184b6c21b83a))
* **error:** complete error recovery enhancement ([3d3b739](https://github.com/burnt-labs/xion-agent-toolkit/commit/3d3b739a4ac8d3bd737da249b2ad22685c83ea1d))
* Phase 2 & Phase 3 - CI/CD Output, Predicted Address, Batch Treasury Ops ([bcc2fc9](https://github.com/burnt-labs/xion-agent-toolkit/commit/bcc2fc921ea23c6e4038031c4a8cd3736d4b8f74))
* **phase2:** implement error recovery and transaction monitoring ([12c0173](https://github.com/burnt-labs/xion-agent-toolkit/commit/12c0173228dc5c0f69ed9b71e34f9bcd5c944716))
* **phase3:** add Predicted Address Computation and Batch Treasury Operations ([101cafa](https://github.com/burnt-labs/xion-agent-toolkit/commit/101cafaa3589cc865a6c7321ca01bae74a54cbb8))
* **skills:** add parameter validation framework for AI agents ([d2b08c6](https://github.com/burnt-labs/xion-agent-toolkit/commit/d2b08c6798e5ef937636afaacae0e3d173afb8ab))
* **skills:** add parameter validation framework for AI agents ([5a796d9](https://github.com/burnt-labs/xion-agent-toolkit/commit/5a796d9ed36d55f419b5d1ef7bccf8fba4cfe252))
* **tests:** Add mock data and skill test scripts for Skills Test Framework ([b10c525](https://github.com/burnt-labs/xion-agent-toolkit/commit/b10c5259d0950d81cd73a88f1f1de0739f7e45df))
* **tests:** add Skills Test Framework ([a289992](https://github.com/burnt-labs/xion-agent-toolkit/commit/a289992e49ba0e2cc6875c6ed2a53150df848d6e))


### Bug Fixes

* **ci:** use absolute path for xion-toolkit symlink ([d92b79b](https://github.com/burnt-labs/xion-agent-toolkit/commit/d92b79bddb0858fea996fe2d04414845f398a353))
* **lint:** resolve shellcheck warnings in run_all.sh ([ca200c5](https://github.com/burnt-labs/xion-agent-toolkit/commit/ca200c52045ff5d83fa5274cc5ec7fb9c3266169))
* **qc:** complete P1 and P2 issue fixes ([d166c61](https://github.com/burnt-labs/xion-agent-toolkit/commit/d166c61021947ea2c417b0e2a7480318e4814728))
* **qc:** resolve all issues from QC cross-review (P0-P3) ([30f06b6](https://github.com/burnt-labs/xion-agent-toolkit/commit/30f06b615587a794878a60064536b76f4b028fd4))
* **qc:** resolve all P3 low-priority issues from cross-review ([0c3fb15](https://github.com/burnt-labs/xion-agent-toolkit/commit/0c3fb15270baef59d31de4906742d4019bf040a4))
* **qc:** resolve critical issues from cross-review ([66d3615](https://github.com/burnt-labs/xion-agent-toolkit/commit/66d36154296ded80661821f85c7abb6f04640d69))
* **skills:** resolve non-blocking QC warnings ([f0586c8](https://github.com/burnt-labs/xion-agent-toolkit/commit/f0586c8c66c0cc8a29231414e1024aea061f1a4c))
* **skills:** resolve QC critical issues ([866e8e3](https://github.com/burnt-labs/xion-agent-toolkit/commit/866e8e390dc6fc059ed064de5a75a863c0eda666))
* **tx:** address QC review critical issues ([5e9370b](https://github.com/burnt-labs/xion-agent-toolkit/commit/5e9370b1aefb8df1dc19b57134aee843d883bfa7))


### Refactoring

* **ci:** merge workflows into unified ci.yml ([c543e9c](https://github.com/burnt-labs/xion-agent-toolkit/commit/c543e9c672c7d36b50e3d63b5f20d6c3c37232d3))
* **ci:** separate E2E tests, reorganize workflows ([e76a61e](https://github.com/burnt-labs/xion-agent-toolkit/commit/e76a61e965f85157cb412c46d466a0cc00031cce))
* **ci:** test-skills.yml build xion-toolkit locally ([957f810](https://github.com/burnt-labs/xion-agent-toolkit/commit/957f810a513f2f5e60cdac4c362bc83251ff3bbd))
* **ci:** test-skills.yml download binary from CI with fallback ([f995cb7](https://github.com/burnt-labs/xion-agent-toolkit/commit/f995cb7d584ba0831c0bf3a9e285adc681c20e1d))


### Documentation

* **contributing:** add shell completion setup tip ([e77c5fc](https://github.com/burnt-labs/xion-agent-toolkit/commit/e77c5fcbdb95bb073b87968378cc765bf7dba998))
* **CONTRIBUTING:** enhance contribution guidelines and documentation structure ([4ac23a5](https://github.com/burnt-labs/xion-agent-toolkit/commit/4ac23a5cb28df78433576ef19832518879d9d0cd))
* **phase2:** complete Phase 2 P1 documentation ([94ede50](https://github.com/burnt-labs/xion-agent-toolkit/commit/94ede5051c9d061774bd1e203c05dbecb8562ef5))
* **plans:** add Phase 2 P1 development plans ([a89ad87](https://github.com/burnt-labs/xion-agent-toolkit/commit/a89ad879e48340ae213066837bb9e95f3542dfaf))
* **plans:** complete Phase 2 with Skills Test Framework ([06ea47f](https://github.com/burnt-labs/xion-agent-toolkit/commit/06ea47febab677a591502f8669acf8e52fbe2b50))
* **plans:** update Phase 2 status - P1 features complete ([5395eac](https://github.com/burnt-labs/xion-agent-toolkit/commit/5395eac492e84abfa29efcb6f879d2aa3cf74371))
* **plans:** update status - tx monitoring in review ([5ace516](https://github.com/burnt-labs/xion-agent-toolkit/commit/5ace5161ec65404913245ebf50886f651878106d))
* **plan:** Update skill-param-validation checklist - QA SIGN-OFF ([a1d9de1](https://github.com/burnt-labs/xion-agent-toolkit/commit/a1d9de11df39ba3639f36b985caa27c9b015eefb))
* **readme:** restructure for human users ([61c1ad7](https://github.com/burnt-labs/xion-agent-toolkit/commit/61c1ad7a941064d13f267021f2006ed91ee097a1))
* simplify shell completion section in README and QUICK-REFERENCE ([eb00706](https://github.com/burnt-labs/xion-agent-toolkit/commit/eb007061a7ae9bc6ae15a84267af6312faa4d15c))
* **skill:** Fix SKILL.md Quick Reference warnings ([0a00526](https://github.com/burnt-labs/xion-agent-toolkit/commit/0a0052607aac3dd8641dcac4b9978056aa862517))
* update documentation for Phase 2 and Phase 3 features ([82f5826](https://github.com/burnt-labs/xion-agent-toolkit/commit/82f5826cb96a6112f3d15fc81d457ea9af2257f5))
* update plan status with QC round 2 results ([097f76d](https://github.com/burnt-labs/xion-agent-toolkit/commit/097f76d1dba31dc3ee2a2edddc67dd62d1894168))

## [0.7.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.6.0...0.7.0) (2026-03-14)


### Features

* **account:** add account info command ([53776c8](https://github.com/burnt-labs/xion-agent-toolkit/commit/53776c8527a822ccc48e34e485f0ebad9b47f824))
* **account:** add MetaAccount info command ([157b354](https://github.com/burnt-labs/xion-agent-toolkit/commit/157b3542d5665518b73cce1894324cc17d52e7c5))
* **account:** rewrite account info to use OAuth2 API ([d0f1d26](https://github.com/burnt-labs/xion-agent-toolkit/commit/d0f1d262a09d7056d31acb5126219b8a6c5a33ae))
* Asset Builder, Batch Operations, Extended Grants, and MetaAccount Info ([057edc0](https://github.com/burnt-labs/xion-agent-toolkit/commit/057edc05615dec7a6b0b5d8d54e41406c28f7caf))
* **asset:** add Asset Builder module for CW721 NFT deployment and minting ([4fc0919](https://github.com/burnt-labs/xion-agent-toolkit/commit/4fc0919ed52338a2324b16898ff37d3e21d0ea7d))
* **asset:** add CW721 variant support for Phase 2 ([f2874ce](https://github.com/burnt-labs/xion-agent-toolkit/commit/f2874ce8b10a5713a69182338bd19ffe2b45f987))
* **asset:** add Phase 3 features - address prediction and batch minting ([4c405cb](https://github.com/burnt-labs/xion-agent-toolkit/commit/4c405cbfe54c8640d36f371421265365fa327882))
* **batch:** add batch operations for multi-message transactions ([7e2e2de](https://github.com/burnt-labs/xion-agent-toolkit/commit/7e2e2de79643e39a36312786b04839de08c3e8e2))
* **skills:** add xion-asset skill for CW721 NFT operations ([b078ce0](https://github.com/burnt-labs/xion-agent-toolkit/commit/b078ce0487653f0f0f28e8b17d0d8d3d7443603b))
* **treasury:** add 12 new grant presets for extended type support ([e7acbd5](https://github.com/burnt-labs/xion-agent-toolkit/commit/e7acbd52d635ca9fe7ab12de09d60379bcda4860))
* **treasury:** add is_oauth2_app and name support to params update ([6a2e3e7](https://github.com/burnt-labs/xion-agent-toolkit/commit/6a2e3e7b411459a8b2b72bc351149196b932861e))


### Bug Fixes

* **asset:** add missing re-export of AssetBuilderManager ([81e31aa](https://github.com/burnt-labs/xion-agent-toolkit/commit/81e31aab7c8cb7ebd909a5efde5d171aa5dd019b))
* **skills:** review and optimize all skills ([d8516ba](https://github.com/burnt-labs/xion-agent-toolkit/commit/d8516baf0dd15b2c77f92e5916b1e50206ae52c7))
* **tests:** add trap cleanup and consistent bash options ([a26d6b9](https://github.com/burnt-labs/xion-agent-toolkit/commit/a26d6b9c1fa2a795d37ea827f4779a0df930f0f4))
* **treasury:** add validation and tests for params update ([f191d5e](https://github.com/burnt-labs/xion-agent-toolkit/commit/f191d5ee1f827ab731ecda33831eead375172d9b))


### Documentation

* add Asset Builder documentation for Phase 1+2+3 ([446c4b7](https://github.com/burnt-labs/xion-agent-toolkit/commit/446c4b705ede8b61cc1cbfabeb17a8baf7668e84))
* add QUICK-REFERENCE.md links to all documentation files ([94f5acf](https://github.com/burnt-labs/xion-agent-toolkit/commit/94f5acf907bf0bc2c3e611eb36a00576b592e6ff))
* optimize documentation structure and remove crates.io references ([0a90e22](https://github.com/burnt-labs/xion-agent-toolkit/commit/0a90e227c371c63d6b6335c068958113016c91bb))
* **plans:** add feature roadmap and detailed plan documents ([c353caf](https://github.com/burnt-labs/xion-agent-toolkit/commit/c353caf8d7011f7f5f305521fa3ae81f7f755899))
* **plans:** mark Phase 1 features as completed, add E2E tests ([db669e5](https://github.com/burnt-labs/xion-agent-toolkit/commit/db669e5f87f7888d63c10f6f871789418eefedc2))
* **plans:** update feature roadmap and status for Phase 1 completion ([5a13a46](https://github.com/burnt-labs/xion-agent-toolkit/commit/5a13a4678adca612ba35600fe940b59b092bd182))
* update cli-reference with --name and --is-oauth2-app flags ([9ddc6f3](https://github.com/burnt-labs/xion-agent-toolkit/commit/9ddc6f320993b84d66b11fbc0d030e9c089a5a21))


### Chores

* archive completed plans and improve docs for AI agents ([b326d75](https://github.com/burnt-labs/xion-agent-toolkit/commit/b326d7571146813c2d8942ef90fcc577362892e8))
* archive plans, improve docs for AI agents, and add params update support ([62ac467](https://github.com/burnt-labs/xion-agent-toolkit/commit/62ac46783436558717676df4d3bb134da9ee400f))

## [0.6.0](https://github.com/burnt-labs/xion-agent-toolkit/compare/0.5.0...0.6.0) (2026-03-11)


### Features

* **cli:** add contract query and treasury export/import commands ([35ee428](https://github.com/burnt-labs/xion-agent-toolkit/commit/35ee4289b41c2ab1f4b9deb31181d13bdc6be6a5))
* **cli:** add contract query and treasury export/import commands ([ddfde4e](https://github.com/burnt-labs/xion-agent-toolkit/commit/ddfde4e1e8eee046d669492f338a8f0811431670))
* Skills documentation improvements and CLI enhancements ([c5d9557](https://github.com/burnt-labs/xion-agent-toolkit/commit/c5d9557290095c8ec2cb2399e523a276ac3222fd))


### Documentation

* remove manual skills installation, keep only npx skills add method ([e790450](https://github.com/burnt-labs/xion-agent-toolkit/commit/e790450cb5a236e995a74cc9a56a4d748d6c73da))
* remove manual skills installation, keep only npx skills add method ([b2e4d0a](https://github.com/burnt-labs/xion-agent-toolkit/commit/b2e4d0a5a3bf6a5ade77b1fedfe432eee0109125))

## [0.5.0](https://github.com/btspoony/xion-agent-toolkit/compare/0.4.3...0.5.0) (2026-03-11)


### Features

* **cli:** add contract execute command ([017d44f](https://github.com/btspoony/xion-agent-toolkit/commit/017d44f0b2ae5dee83121db02270718aa1ffc159))
* contract execute command and wiremock integration tests ([e01a2b6](https://github.com/btspoony/xion-agent-toolkit/commit/e01a2b6f5a9a6574d6d7949c153810c672c418e2))
* **skills:** integrate with xion-skills and add xion-dev entry skill ([302bae7](https://github.com/btspoony/xion-agent-toolkit/commit/302bae71b27de1eeb5d4adf9f3156e8ce1b64e9c))
* **skills:** integrate with xion-skills and comprehensive documentation improvement ([869e6c4](https://github.com/btspoony/xion-agent-toolkit/commit/869e6c468197032a5d32fc56665e5735694c96a9))


### Bug Fixes

* **deps:** update quinn-proto to version 0.11.14 ([4e5c496](https://github.com/btspoony/xion-agent-toolkit/commit/4e5c49621fbc5bd57785e2995161de07b6b37c19))


### Refactoring

* **skills:** optimize descriptions and structure for skills.sh ([0f6a71a](https://github.com/btspoony/xion-agent-toolkit/commit/0f6a71adcf5e8caea437fc5250ac44b90db1b72b))


### Documentation

* add AI Agent installation guide and skills.sh support ([50f2efa](https://github.com/btspoony/xion-agent-toolkit/commit/50f2efa4430cc6a3abe958124ffc545e39194dc4))
* **cli-reference:** add contract execute command documentation ([5c5b9f5](https://github.com/btspoony/xion-agent-toolkit/commit/5c5b9f5cf594a8aa09aceb7d1565130879ea5cbf))
* complete documentation improvement ([9653df6](https://github.com/btspoony/xion-agent-toolkit/commit/9653df6f785a97f8eaa16be6f7173b8789a5edd0))
* enhance README with AI Agent integration instructions ([212c527](https://github.com/btspoony/xion-agent-toolkit/commit/212c52773486d6e21a9a4d89f7ccc11a95c0302d))
* update plan with skill optimization details ([7418022](https://github.com/btspoony/xion-agent-toolkit/commit/74180224a8fd9e28831322e9812ce259b6706a6f))


### Tests

* replace mockito with wiremock for async integration tests ([96b517b](https://github.com/btspoony/xion-agent-toolkit/commit/96b517b0611918b42dd4627f44e973dab31e07a3))

## [0.4.3](https://github.com/btspoony/xion-agent-toolkit/compare/0.4.2...0.4.3) (2026-03-09)


### Bug Fixes

* **release:** avoid draft recursion and repo-less dispatch ([0993528](https://github.com/btspoony/xion-agent-toolkit/commit/0993528d7542a59fc9123e85c9bfdaf46219a681))
* **release:** avoid recursive release PR creation ([5505d0a](https://github.com/btspoony/xion-agent-toolkit/commit/5505d0a56751739dc47f97269f41503e0965ae57))
* **release:** remove Linux musl target ([bca29c0](https://github.com/btspoony/xion-agent-toolkit/commit/bca29c06db4535c5cb6d09bc60189c72d5bff19c))
* **release:** remove Linux musl target from documentation ([25b77fa](https://github.com/btspoony/xion-agent-toolkit/commit/25b77fa055720a8eb3b35534984e91ec97f4f055))

## [0.4.2](https://github.com/btspoony/xion-agent-toolkit/compare/0.4.1...0.4.2) (2026-03-09)


### Bug Fixes

* **release:** dispatch cargo-dist after release creation ([#7](https://github.com/btspoony/xion-agent-toolkit/issues/7)) ([5dfab86](https://github.com/btspoony/xion-agent-toolkit/commit/5dfab867227c6d3a0192fc5762884454499fa32c))

## [0.4.1](https://github.com/btspoony/xion-agent-toolkit/compare/v0.4.0...0.4.1) (2026-03-09)


### Bug Fixes

* **release:** update release-please configuration ([#5](https://github.com/btspoony/xion-agent-toolkit/issues/5)) ([1e7d05a](https://github.com/btspoony/xion-agent-toolkit/commit/1e7d05a7f16290617d28e4f437868d52da9e4406))

## [0.4.0] (2026-03-09)

### Features

* **ci:** add release-please for automated release management ([8f534ae](https://github.com/btspoony/xion-agent-toolkit/commit/8f534aef197159c5adaffb31f215637c09f8d145))
* **cli:** add generic contract instantiation commands ([ae430bc](https://github.com/btspoony/xion-agent-toolkit/commit/ae430bc456be5fb4df6a9aaa2bf53f52b823391a))
* **cli:** Complete Phase 2.4 - CLI integration ([b1a53d9](https://github.com/btspoony/xion-agent-toolkit/commit/b1a53d935a0aa0d5d2db4fd7abea7803b3131452))
* **cli:** Initialize Xion Agent Toolkit with basic CLI framework ([0eaff64](https://github.com/btspoony/xion-agent-toolkit/commit/0eaff6441cc2e3a5fa7163038db514ef07d1f507))
* **config:** Enhance configuration management and OAuth2 endpoint discovery ([cbb9a50](https://github.com/btspoony/xion-agent-toolkit/commit/cbb9a5019ed5bc4f75614db5f3444bf72fcec71d))
* **config:** replace OS keyring with AES-256-GCM encrypted files ([8f6c64b](https://github.com/btspoony/xion-agent-toolkit/commit/8f6c64bbcf261426c04a6551c26c789f1fbb2173))
* implement grant-config and fee-config CLI commands ([85fc4a0](https://github.com/btspoony/xion-agent-toolkit/commit/85fc4a0d8e54fe203724106d50fae06f89cbc77a))
* **oauth:** add refresh token expiration tracking ([26684fd](https://github.com/btspoony/xion-agent-toolkit/commit/26684fdf6308786d89f67b43a7f523c812091fbd))
* **oauth:** Complete Phase 2 - OAuth2 client orchestration ([a9970a1](https://github.com/btspoony/xion-agent-toolkit/commit/a9970a1d57138372b87b337c61992d2d7c210a1b))
* **oauth:** Complete Phase 2.1 - OAuth2 infrastructure ([ecdcc15](https://github.com/btspoony/xion-agent-toolkit/commit/ecdcc156660d4ce6d1dba2014253510951b61662))
* **oauth:** Complete Phase 2.2 - Callback Server & Token Manager ([c75072d](https://github.com/btspoony/xion-agent-toolkit/commit/c75072d7c10a3cc2a667ba5803556600a0901b58))
* **plans:** Add status.json for project planning and update treasury-automation.md with OAuth2 improvements ([f74384b](https://github.com/btspoony/xion-agent-toolkit/commit/f74384b313be86b19bf38ddc806c78c61588970b))
* **skills:** Complete Phase 4 - Agent Skills implementation ([a70f253](https://github.com/btspoony/xion-agent-toolkit/commit/a70f253120801942328d097001f170977d723373))
* **skills:** implement fund.sh and withdraw.sh scripts ([ff69086](https://github.com/btspoony/xion-agent-toolkit/commit/ff6908696e3225d1cd9767f235708842d44f3ae6))
* **treasury:** add admin management, params update, and chain query ([6873ea8](https://github.com/btspoony/xion-agent-toolkit/commit/6873ea8e4b3ba3b34cde783bf6c4ef49cdc2de86))
* **treasury:** add create command with encoding support ([7bef99e](https://github.com/btspoony/xion-agent-toolkit/commit/7bef99e34ebbe628a89d52fa768091d9962b89f0))
* **treasury:** add transaction format fix plan and update status ([2d9baf2](https://github.com/btspoony/xion-agent-toolkit/commit/2d9baf2e49e852d4eabfec837f1fdb6475c063a8))
* **treasury:** add wait_for_treasury_creation polling and integration tests ([71360bb](https://github.com/btspoony/xion-agent-toolkit/commit/71360bbabdbcb98240fc166192ff111a375ff059))
* **treasury:** enhance grant-config with presets and security rules ([5e120d4](https://github.com/btspoony/xion-agent-toolkit/commit/5e120d42bc3575fbaa77c539dcd11e304c2d81cd))
* **treasury:** implement fund and withdraw operations ([d5b8243](https://github.com/btspoony/xion-agent-toolkit/commit/d5b824368e0504b153f2def99c7a426d89278486))
* **treasury:** Implement Phase 3 - Treasury management ([ca1f082](https://github.com/btspoony/xion-agent-toolkit/commit/ca1f0820968868e159ecb9323df46301fd471193))


### Bug Fixes

* **cli:** Fix compilation errors and duplicate code ([8c45fa4](https://github.com/btspoony/xion-agent-toolkit/commit/8c45fa4fe72e44d6f3717927d39646150ca6c07b))
* **cli:** normalize filter_type from kebab-case to snake_case ([1524355](https://github.com/btspoony/xion-agent-toolkit/commit/1524355e2f17a087a529cfb117fa90e2d13e4ef5))
* **docs:** add network_name field to all NetworkConfig examples ([89d3d38](https://github.com/btspoony/xion-agent-toolkit/commit/89d3d38a8ec475818689d025d49d14ccb5b87e22))
* **docs:** Fix doc test placeholders ([597ffd5](https://github.com/btspoony/xion-agent-toolkit/commit/597ffd55b108860f373430683737998f42f08211))
* **oauth:** call /api/v1/me to get MetaAccount address ([a69814a](https://github.com/btspoony/xion-agent-toolkit/commit/a69814a2d0e857f126adab05c3176f82191c6dda))
* **plans:** update treasury plans progress and notes ([29672ea](https://github.com/btspoony/xion-agent-toolkit/commit/29672eaef521eb3d79bbed02a72bf30b108ad0a8))
* resolve CI clippy errors and simplify withdraw command ([0276265](https://github.com/btspoony/xion-agent-toolkit/commit/0276265849bd148470aa7bd32f17deedc6177208))
* **skills:** correct treasury create script flags ([1120f9e](https://github.com/btspoony/xion-agent-toolkit/commit/1120f9e664e4072c47033a99580fabace96e4921))
* **test:** add serial(encryption_key) to tests modifying env var ([368299c](https://github.com/btspoony/xion-agent-toolkit/commit/368299c0d126dfb3d4132bcaf9530ba1906007fa))
* **test:** use consistent serial group for encryption key tests ([4ec9e9b](https://github.com/btspoony/xion-agent-toolkit/commit/4ec9e9b52b1fbc0d0a3d7c0f37b36940159cb7d9))
* **transaction:** update transaction format analysis and root cause documentation ([eda96e1](https://github.com/btspoony/xion-agent-toolkit/commit/eda96e1c474881f505f8ef615a1616ba039b24ee))
* **treasury:** correct Coin protobuf field order ([2a39216](https://github.com/btspoony/xion-agent-toolkit/commit/2a39216b77b9eb2deee04ad94b9789d2e923f958))
* **treasury:** correct OAuth2 API message format ([4d8b54b](https://github.com/btspoony/xion-agent-toolkit/commit/4d8b54bcbbd2f8931f0cb4fb1131049df148dc36))
* **treasury:** handle Option&lt;ProtobufAny&gt; correctly in manager.rs ([f98896b](https://github.com/btspoony/xion-agent-toolkit/commit/f98896bab02fa06e8d81ad05b4b233073deb092d))
* **treasury:** pass correct type_url in grant config ([7170e21](https://github.com/btspoony/xion-agent-toolkit/commit/7170e21cf406ebe35c658fb421b3b853aadc1176))
* **treasury:** standardize transaction message formats for treasury operations ([a810606](https://github.com/btspoony/xion-agent-toolkit/commit/a810606284c6a5998d42260f22194061d6dddda9))
* **treasury:** use Binary type for protobuf Any value field ([f87c0fe](https://github.com/btspoony/xion-agent-toolkit/commit/f87c0fe32292f4cadb78cb052c9b478adeeb41ae))
* **treasury:** use camelCase for API field names ([111eddb](https://github.com/btspoony/xion-agent-toolkit/commit/111eddb79a47efc32857cf4d0437bc35f2b218b1))
* **treasury:** use number array encoding for msg/salt fields ([08346c1](https://github.com/btspoony/xion-agent-toolkit/commit/08346c143b22ad9666dbead22016a5a79a0ebb8d))
* **treasury:** use raw JSON object for MsgExecuteContract.msg field ([b1607ed](https://github.com/btspoony/xion-agent-toolkit/commit/b1607ed28fb5ee10c454b22608043da6f90b3274))


### Refactoring

* **cli:** Move instantiate commands from treasury to contract subcommand ([b571e9d](https://github.com/btspoony/xion-agent-toolkit/commit/b571e9de91d2c37dc54abdbcd6867e369187176c))
* **cli:** rename binary from 'xion' to 'xion-toolkit' ([a6b5422](https://github.com/btspoony/xion-agent-toolkit/commit/a6b5422e359df3201fe1cf4775e80fdc6d88eeba))
* **config:** remove local network configuration ([ad64175](https://github.com/btspoony/xion-agent-toolkit/commit/ad64175eddf2d910131c1fab1ea8667f7e23dfe9))
* **config:** rename XION_TOOLkit_key to XION_ci_encryption_key ([6b76a15](https://github.com/btspoony/xion-agent-toolkit/commit/6b76a15c09f3f41173d2f538059ff522ee09af5b))
* **config:** Separate network config from user credentials ([6940718](https://github.com/btspoony/xion-agent-toolkit/commit/6940718e9d156337562cf60d20537441a2cc957b))
* Rename project from xion-agent-cli to xion-agent-toolkit ([e12771f](https://github.com/btspoony/xion-agent-toolkit/commit/e12771fa59ff4b743dbc51061fdf45e664c557f8))
* **tests:** reorganize test scripts and add comprehensive E2E tests ([1d7e3ef](https://github.com/btspoony/xion-agent-toolkit/commit/1d7e3ef7142b54caf8c1d7d00a4d775ed097c97d))
* **treasury:** add generic contract instantiation methods ([b3bd0cd](https://github.com/btspoony/xion-agent-toolkit/commit/b3bd0cd4e41491fbecf6a54011a1380fc2bb5a8a))
* **treasury:** extract common broadcast_execute_contract helper ([3cb6840](https://github.com/btspoony/xion-agent-toolkit/commit/3cb6840b82ef2073bcce9ea2219dd9a1d61f250f))
* **treasury:** standardize JSON formatting and encoding for treasury messages ([65a65c4](https://github.com/btspoony/xion-agent-toolkit/commit/65a65c4104899d5481ecc1ce1106a1bcb072abbb))
* **treasury:** use DaoDao Indexer for listing treasuries ([1cf34a1](https://github.com/btspoony/xion-agent-toolkit/commit/1cf34a1cffecf50b604a1c6e37003b887f10e191))
* **treasury:** use DaoDao Indexer for query_treasury ([12458e5](https://github.com/btspoony/xion-agent-toolkit/commit/12458e50475875233672acfd0c214efa2d4e0abf))
* use official types from xion-types and treasury crates ([16e5df1](https://github.com/btspoony/xion-agent-toolkit/commit/16e5df1acf9563aa7824f4e03e8992bb58d92598))


### Documentation

* add key reference implementations to AGENTS.md ([a6ef783](https://github.com/btspoony/xion-agent-toolkit/commit/a6ef7834f43a55bc213b93b5aa70725bfa8a0caf))
* add pre-commit checklist to AGENTS.md ([ffe89cb](https://github.com/btspoony/xion-agent-toolkit/commit/ffe89cbb83da41a75caa6f72ddcb90854063ea81))
* add test serialization rules to AGENTS.md ([efe2a60](https://github.com/btspoony/xion-agent-toolkit/commit/efe2a60da31f57ac7d6045cf339736fd86c66b82))
* **agents:** Add language standards for conversation and documentation ([fb9cc64](https://github.com/btspoony/xion-agent-toolkit/commit/fb9cc64e6cdf10bcbcccb4df4deca924fb9bca00))
* **AGENTS:** add OAuth2 API service message formats and encoding rules ([d94e654](https://github.com/btspoony/xion-agent-toolkit/commit/d94e65454fa360f946ae423bd3bcda0f34063408))
* Comprehensive documentation update ([aea210e](https://github.com/btspoony/xion-agent-toolkit/commit/aea210e80f6db2bfde6e4adc98282c3e04cadeab))
* **e2e:** update test results and investigation status ([e0949a7](https://github.com/btspoony/xion-agent-toolkit/commit/e0949a70ce8cd78f539fa8c153d32dd19eaee45f))
* **plan:** Clarify instantiate command location in plan background ([0fef8dd](https://github.com/btspoony/xion-agent-toolkit/commit/0fef8dd1c0aad9e352650ac1466d8633b125c6cb))
* **plan:** mark release-please automation as complete ([7d4b94e](https://github.com/btspoony/xion-agent-toolkit/commit/7d4b94e18e5390f87f7e5471543ef13508b903e0))
* **plans:** add contract-instantiate-refactor plan ([e5f3cb8](https://github.com/btspoony/xion-agent-toolkit/commit/e5f3cb8d5f535f2b1cb7769cf19a68ee966d432b))
* **plans:** add future enhancement plans ([a26ac3d](https://github.com/btspoony/xion-agent-toolkit/commit/a26ac3d87f104ff857573100d3950f1ffa97ab97))
* **plans:** complete E2E testing and update OAuth2 API documentation ([bfddb6b](https://github.com/btspoony/xion-agent-toolkit/commit/bfddb6bc79307abd6e9f1a22d67489f7dee482cb))
* **plans:** complete treasury-enhancements with sign-off ([d4f33c3](https://github.com/btspoony/xion-agent-toolkit/commit/d4f33c323286afb585f31823cf202132e4122388))
* **plans:** split documentation-and-e2e into two separate plans ([be342b0](https://github.com/btspoony/xion-agent-toolkit/commit/be342b05155283a16b288944b800ae610861c252))
* **plans:** update OAuth2 PKCE implementation details and add new files ([05aad10](https://github.com/btspoony/xion-agent-toolkit/commit/05aad109e70ca6e4dd0e21e6d3b20d90bd55c46a))
* **plans:** update progress to 98% with verified xion_address fix ([551d31d](https://github.com/btspoony/xion-agent-toolkit/commit/551d31dc0ea600c706130be8b522d7b423ae6a39))
* **plans:** update treasury-automation progress to 95% ([c8dc4f4](https://github.com/btspoony/xion-agent-toolkit/commit/c8dc4f48d49dd5ad5ba066a751e3d128675a859d))
* **plans:** update treasury-enhancements plan with attribute management ([ecb9a7a](https://github.com/btspoony/xion-agent-toolkit/commit/ecb9a7a9df983e66edc8fcc2f4294a0d41e83e10))
* **plan:** Update checklist - Phase 1 fully completed ([13292b0](https://github.com/btspoony/xion-agent-toolkit/commit/13292b0529a648af573a6ff2cfdeb6f70dca3fde))
* **plan:** Update treasury-automation checklist - Phase 1 completed ([c8a3e2c](https://github.com/btspoony/xion-agent-toolkit/commit/c8a3e2ce8543d8d374a45f59458e163e413a169c))
* **plan:** Update treasury-automation.md - Phase 2 & 3 completed ([90546d7](https://github.com/btspoony/xion-agent-toolkit/commit/90546d73eb133c9670246b65d535e8fe421b3486))
* **readme:** Update configuration architecture documentation ([c6994b0](https://github.com/btspoony/xion-agent-toolkit/commit/c6994b097d6c0a5291b046f84d7be5e5d7074e62))
* reorganize documentation structure ([35dfae9](https://github.com/btspoony/xion-agent-toolkit/commit/35dfae9a5179ff6aa2fa866465971f4610917c89))
* update .env.example and CONTRIBUTING.md for OAuth2 configuration ([5675164](https://github.com/btspoony/xion-agent-toolkit/commit/56751642cc65ad448d1831521e8e5e348c84b01a))
* update CHANGELOG for v0.2.0 release ([969752b](https://github.com/btspoony/xion-agent-toolkit/commit/969752bca2688c46d2e7e888c6500e7d19552a04))
* update CHANGELOG with E2E test reorganization ([27f89ca](https://github.com/btspoony/xion-agent-toolkit/commit/27f89ca95f71173ae5d9c38976f4de66a4982632))
* update documentation with new CLI commands ([37d0828](https://github.com/btspoony/xion-agent-toolkit/commit/37d0828f4cbed92723f42cafc0fd6734545c1609))
* update E2E testing progress to 70% ([2f37e57](https://github.com/btspoony/xion-agent-toolkit/commit/2f37e57240df7d4109ee17cd707d70ba8b4da5d7))
* update lang ([e2ef336](https://github.com/btspoony/xion-agent-toolkit/commit/e2ef336667c889bbf223149aa72e6fea1bc0faeb))
* update plan with type refactoring status ([c059765](https://github.com/btspoony/xion-agent-toolkit/commit/c059765a5a87b7467820778ce3ba38098c386c79))
* update plans and skills for treasury create feature ([fbcd56c](https://github.com/btspoony/xion-agent-toolkit/commit/fbcd56cad220acf08199029d5b1916f1e8891612))
* update SKILL.md and plans/status.json for grant/fee config ([200acdf](https://github.com/btspoony/xion-agent-toolkit/commit/200acdf063ed1aab01d5ae97a84d4e2695231932))
* update treasury debug plan with OAuth2 API format findings ([1214953](https://github.com/btspoony/xion-agent-toolkit/commit/121495330f8315a95d63be40cd7935b199d5df85))


### Chores

* add gitnexus ([412d0e4](https://github.com/btspoony/xion-agent-toolkit/commit/412d0e464c5146a0163491b8a556a9bfbc3bd107))
* **ci:** inject OAuth client IDs into release workflow ([2b0c571](https://github.com/btspoony/xion-agent-toolkit/commit/2b0c57169b9ebf66841a81de9b62b0008e54b154))
* **ci:** use github-build-setup for OAuth client IDs in release workflow ([48f6369](https://github.com/btspoony/xion-agent-toolkit/commit/48f6369b38d5c327cca475fd381e437018835f23))
* clean up compiler warnings and dead code ([43bbf2e](https://github.com/btspoony/xion-agent-toolkit/commit/43bbf2edb114a40b63d25a98361e390a28373dbd))
* **docs:** enhance AGENTS.md and repository structure for clarity ([68b060f](https://github.com/btspoony/xion-agent-toolkit/commit/68b060f1029a7777de8d763cf1cbe7e2fe80c0ab))
* **main:** release xion-agent-toolkit 0.3.0 ([d80db76](https://github.com/btspoony/xion-agent-toolkit/commit/d80db766ed46c0d67b53f525977e608258d71dc9))
* **release:** add cargo-dist for automated release process ([b01941e](https://github.com/btspoony/xion-agent-toolkit/commit/b01941ebccb6fcf30345726e550c3c55333e5c4d))
* **release:** use vX.Y.Z tag format (include-component-in-tag: false) ([d503578](https://github.com/btspoony/xion-agent-toolkit/commit/d503578a8cbacb8ba61e41ee101b87138d84e05a))
* remove unnecessary docs and examples ([ec0c449](https://github.com/btspoony/xion-agent-toolkit/commit/ec0c44999e4243ce50627615ba1803ce5dc1bbaa))
* update gitnexus ([ab51959](https://github.com/btspoony/xion-agent-toolkit/commit/ab51959137c9fe5c6dbe6fe8edad891c0695d418))
* Update license information and modify README ([4198c8d](https://github.com/btspoony/xion-agent-toolkit/commit/4198c8d971e80ed32aba2639ab48946d681b9bf6))
