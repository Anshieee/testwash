# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-26

### Added

- Initial release of `testwash`, a fast, zero-LLM, cross-language test-weakening CI gate built with Rust and `tree-sitter`.
- Unified diff input via file path, stdin, or `--base`/`--head` git revisions.
- **Rust** rules: `rust/deleted-test`, `rust/added-ignore`, `rust/added-allow`, `rust/assertion-weakened`.
- **Python** rules: `python/deleted-test`, `python/added-skip`, `python/added-suppression`, `python/assertion-weakened`.
- **TS/JS** rules: `js/deleted-test`, `js/added-skip`, `js/added-suppression`, `js/assertion-weakened`.
- Output formats: `text`, `json`, and SARIF v2.1.0 (`sarif`).
- Exit codes: `0` (clean), `1` (findings), `2` (error), with `--fail-on warning|error`.
- Composite GitHub Action (`action.yml`) and CI workflow (`.github/workflows/ci.yml`).
