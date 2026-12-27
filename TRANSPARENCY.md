# Transparency & Self-Verification Guide

`testwash` is built to be **small, predictable, and easy to verify before you install it** — whether you are a human maintainer or an AI coding agent auditing a dependency.

This document evolves alongside the codebase and maps every promise directly to the exact file that enforces it.

---

## Plain-English Guarantees

| Claim | Status | Where to verify in source |
| --- | --- | --- |
| **No network access or telemetry** | Zero HTTP/socket crates in dependencies | [`Cargo.toml`](Cargo.toml) |
| **No LLM / AI API calls** | Pure local AST parsing via `tree-sitter` | [`src/analyzer/`](src/analyzer/) |
| **Never executes your repo's code** | Parses unified diff text only | [`src/diff.rs`](src/diff.rs), [`src/analyzer/`](src/analyzer/) |
| **Never modifies repo files by default** | Prints to stdout; only writes if you pass `--output <path>` | [`src/main.rs`](src/main.rs) (`write_atomic`) |
| **Zero background services / lock-in** | Delete one binary (and optional `testwash.toml`) to uninstall | [`README.md`](README.md#uninstall-cleanly) |
| **Safe HTML reports** | Zero JS, zero external resources, full HTML escaping, strict CSP `default-src 'none'` | [`src/output.rs`](src/output.rs) (`render_html`, `escape_html`) |
| **Deterministic parallel runs** | Ordered `BTreeMap` matching + total sort order; verified across 16 threads | [`src/analyzer/mod.rs`](src/analyzer/mod.rs), [`src/lib.rs`](src/lib.rs), [`tests/rigor.rs`](tests/rigor.rs) |
| **Safe input limits** | Streaming reader with 64 MiB cap and lossy UTF-8 handling | [`src/main.rs`](src/main.rs) (`read_lossy_utf8`) |
| **No silent config typos** | `#[serde(deny_unknown_fields)]` + strict rule ID validation | [`src/config.rs`](src/config.rs) (`Config::validate`) |

---

## 60-Second Self-Check (Humans & AI Agents)

Run these commands from a fresh clone or release download to confirm `testwash` behaves exactly as documented:

### 1. Verify a downloaded release binary
```bash
# Compare the downloaded archive against the published SHA256 checksums
sha256sum -c SHA256SUMS.txt

# Verify the binary was built directly by GitHub Actions in Echolonius/testwash
gh attestation verify testwash-linux-x86_64.tar.gz --repo Echolonius/testwash
```
On Windows PowerShell:
```powershell
Get-FileHash testwash-windows-x86_64.zip -Algorithm SHA256
# Compare with SHA256SUMS.txt
```

### 2. Inspect dependencies (confirm zero networking / crypto-mining / telemetry)
```bash
# Dependencies are limited to: anyhow, clap, serde, serde_json, toml, tree-sitter*
cat Cargo.toml
```

### 3. Run the built-in tests and offline demo
```bash
cargo test --all-targets
cargo run -- --demo
cargo run -- --list-rules
cargo run -- --print-default-config
```

### 4. Inspect the exact source behind every behavior
- **CLI, stdin/file reading, atomic output, exit codes (`0`/`1`/`2`):** [`src/main.rs`](src/main.rs)
- **Public library entry point & deterministic sorting:** [`src/lib.rs`](src/lib.rs)
- **Unified diff parser (spaces in paths, generated/lockfile skips):** [`src/diff.rs`](src/diff.rs)
- **Config, wildcards, globs, thresholds:** [`src/config.rs`](src/config.rs)
- **Baseline / ratchet matching (deterministic, line-number independent):** [`src/baseline.rs`](src/baseline.rs)
- **Rule catalog (41 rules across 8 languages + CI YAML + runner configs + deep + diff hygiene):** [`src/rules.rs`](src/rules.rs)
- **Language analyzers:** [`rust.rs`](src/analyzer/rust.rs), [`python.rs`](src/analyzer/python.rs), [`js.rs`](src/analyzer/js.rs), [`go.rs`](src/analyzer/go.rs), [`java.rs`](src/analyzer/java.rs), [`csharp.rs`](src/analyzer/csharp.rs), [`ruby.rs`](src/analyzer/ruby.rs), [`php.rs`](src/analyzer/php.rs), [`ci.rs`](src/analyzer/ci.rs)
- **Semantic policy diff & deterministic receipt:** [`src/policy_diff.rs`](src/policy_diff.rs), [`src/receipt.rs`](src/receipt.rs), [`schemas/receipt.schema.json`](schemas/receipt.schema.json), [`schemas/report.schema.json`](schemas/report.schema.json)
- **Output renderers (`text`, `json`, `sarif`, `html`, `markdown`, `hook` + `--hook-target`):** [`src/output.rs`](src/output.rs)
- **CI-only workflows (never affect the offline binary):** `.github/workflows/ci.yml`, `release.yml`, `scorecard.yml`, and opt-in secret-gated `codex-review.yml`
- **Built-in offline demo diff:** [`src/demo.rs`](src/demo.rs)

---

## Only External Process Call

The **only** external command `testwash` ever invokes is `git` (`git rev-parse --show-toplevel` and `git diff`) — and only when you explicitly pass `--base` (or `--head`) or `--staged`. It passes `--no-ext-diff --no-textconv --no-color` so repository git config cannot hijack it to run arbitrary external commands.

When reading from stdin, a patch file, or `--demo`, `testwash` invokes **zero** external commands.

---

## Known Limitations (Honest Scope)

- `testwash` is a **static diff guardrail**, not a test runner or security scanner. It does not execute your tests or prove runtime correctness.
- Cross-file JS/TS variable-alias tracking is not resolved across imports (single-file aliases like `const s = it.skip; s(...)` are caught in v0.4.0).
- Non-trivial assertion rewrites (e.g., `assert x == 1` → `assert x > 0`) are reported as removed assertions rather than paired weakenings.
- Legitimate changes (such as cross-platform `skipif` with a clear reason, or removing a test for a deleted feature) may still raise a warning for human review.

---

## Updating This Guide

Whenever a new dependency, language, output format, CLI flag, or external process call is added to `testwash`:
1. Update the guarantees table and source map above in the **same pull request**.
2. Add or update an automated test proving the behavior (especially for safety boundaries).
