# Contributing to testwash

Thank you for your interest in improving `testwash`!

## Development Setup

You need a stable Rust toolchain (with a C compiler for `tree-sitter` grammars).

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

On Windows with the GNU toolchain:

```powershell
cargo +stable-x86_64-pc-windows-gnu fmt --all -- --check
cargo +stable-x86_64-pc-windows-gnu clippy --all-targets -- -D warnings
cargo +stable-x86_64-pc-windows-gnu test --all-targets
```

## Design Principles

- **Zero-LLM & deterministic**: every finding comes from AST inspection of the diff via `tree-sitter`.
- **Fast**: runs in milliseconds per PR diff.
- **Low noise**: strings, comments (except lint/type suppressions), and moved/reformatted code should not trigger false positives.
- **Standard CI integration**: clean `text`, `json`, and `sarif` (v2.1.0) output with predictable exit codes (`0` clean, `1` findings, `2` error).

## Adding a Rule

1. Register the rule metadata in `src/rules.rs`.
2. Implement AST detection in the appropriate analyzer under `src/analyzer/`.
3. Add both **true positive** and **false positive** tests in `tests/integration.rs`.
4. Update `CHANGELOG.md` under `[Unreleased]`.
