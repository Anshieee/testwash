## Summary

Describe what changed and why. Include a minimal diff example if this affects rules or parsing.

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test --locked --all-targets` passes (including regression tests in `tests/rigor.rs` or `tests/integration.rs`)
- [ ] `python3 scripts/gen_report_preview.py --check` passes
- [ ] `python3 benchmarks/run.py --bin target/debug/testwash` passes
- [ ] Registered any new rule ID in `src/rules.rs`
- [ ] Updated `TRANSPARENCY.md` if adding a dependency, CLI flag, output format, or external process call
- [ ] Updated `CHANGELOG.md` for user-visible changes
