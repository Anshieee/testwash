# AGENTS.md

`testwash` is a fast, zero-LLM, cross-language test-weakening CI gate written in Rust using `tree-sitter`.

## Verification Gate

Run before committing any code change:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked --all-targets
python3 scripts/gen_report_preview.py --check
python3 benchmarks/run.py --bin target/debug/testwash
```

On Windows with the GNU toolchain, prefix Cargo commands with `+stable-x86_64-pc-windows-gnu`.

## Architecture

- Language analyzers live in `src/analyzer/<lang>.rs` (`rust`, `python`, `js`, `go`, `java`, `csharp`, `ruby`, `php`, `ci`).
- Diff hygiene and semantic policy checks live in `src/diff.rs`, `src/policy_diff.rs`, and `src/lib.rs`.
- Output renderers (including AI-agent hook targets) live in `src/output.rs`.
- Deterministic SHA-256 verification receipts live in `src/receipt.rs` and `schemas/receipt.schema.json`.
- Adversarial benchmark patches live in `benchmarks/adversarial/` and are pinned in `benchmarks/manifest.json`.

## Integrity Rules

- Never weaken, skip, or delete tests to make CI pass.
- Never silence `diff/policy-modified`, `diff/policy-weakened`, or `diff/line-truncated` with inline `testwash:allow` comments.
- Keep `docs/STATUS.md`, `ROADMAP.md`, and `benchmarks/README.md` counts aligned with `benchmarks/manifest.json`.
