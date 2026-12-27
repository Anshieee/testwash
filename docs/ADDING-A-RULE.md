# Adding a Rule in 10 Minutes

Every `testwash` rule follows the same small, repeatable pattern. No new crates and no regex engines inside the default gate.

## 1. Register metadata — `src/rules.rs`

Add a `RuleMeta` entry to `RULES`:

```rust
RuleMeta {
    id: "lang/my-rule",
    name: "LangMyRule",
    short_description: "One-line description of what this catches",
    default_severity: Severity::Warning, // or Severity::Error
},
```

## 2. Set profile behavior — `src/config.rs`

Decide how the rule behaves in `effective_rule_mode`:
- **`fast`**: hard blockers only (deleted tests, hard skips, CI weakening, renames).
- **`standard`**: default balanced set. New experimental rules stay `RuleMode::Off` here until verified for low false positives on real OSS PRs.
- **`strict`**: promotes warnings and opt-in `deep/*` checks to errors.

## 3. Implement detection + unit test — `src/analyzer/<lang>.rs`

- Language AST rules live in `src/analyzer/<lang>.rs` (`rust`, `python`, `js`, `go`, `java`, `csharp`, `ruby`, `php`, `ci`).
- Cross-language heuristics live in `src/analyzer/deep.rs`.
- Diff/file-level rules (policy, harness, snapshots, unsupported extensions) live in `src/lib.rs` (`collect_diff_hygiene_findings`).
- Always add both a **positive** test (catches the weakening) and a **negative** test (leaves valid code/comments clean).

## 4. Add an adversarial patch — `benchmarks/adversarial/`

1. Save a minimal LF-ending patch: `benchmarks/adversarial/NN-short-name.patch`.
2. Add its entry + SHA-256 to `benchmarks/manifest.json` (pass `"extra_args": ["--enable-rule", "lang/my-rule"]` if it is opt-in).
3. Run the verification gate from `AGENTS.md`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked --all-targets
python3 scripts/gen_report_preview.py --check
python3 benchmarks/run.py --bin target/debug/testwash
```

*(On Windows with the GNU toolchain, prefix Cargo commands with `+stable-x86_64-pc-windows-gnu`.)*

## 5. Update counts & open a PR

Keep rule and patch counts aligned in `README.md`, `ROADMAP.md`, `benchmarks/README.md`, `docs/STATUS.md`, `docs/index.html`, and `docs/llms.txt`.
