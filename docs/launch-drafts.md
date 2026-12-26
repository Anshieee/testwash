# Launch Post Drafts (`testwash`)

> Updated for `v0.14.0` (6 languages + CI YAML, 32 rules). Benchmark numbers below are measured on `v0.13.0` from `benchmarks/manifest.json` (`target\release\testwash.exe`, `6.88 MB` Windows GNU).

---

## 1. Show HN

**Title:** `Show HN: testwash – fast, zero-LLM CI gate that catches weakened tests in git diffs`

**Body:**

When AI coding agents (or rushed humans) get stuck on a failing test, the fastest way to make CI green is often to weaken the test: add `#[ignore]` or `it.skip`, loosen an assertion from `==` to `is not None`, swap in a tautology, or slip `|| true` into a GitHub Actions workflow.

`testwash` is a small, single-binary Rust CLI that scans a `git diff` (file, stdin, `--staged`, or `--base`/`--head`) using `tree-sitter` AST parsing and fails CI if a PR weakens its own tests.

What it covers (32 rules across Rust, Python, TypeScript/JavaScript, Go, Java, C#/.NET, and `.github/workflows/*.yml`):

- Deleted or renamed-away tests, unconditional skips/ignores, `pytestmark = pytest.mark.skip(...)`, `test.fixme`, `#[cfg_attr(..., ignore)]`, `t.Skip`, JUnit `@Disabled`/`@Ignore`, xUnit/NUnit `Skip = ...`/`[Ignore]`
- Weakened assertions, negation flips (`.not.toBe`), self-comparisons (`assert_eq!(x, x)`), loosened numeric tolerances, and empty/tautological test bodies (`--profile strict`)
- Lint/type suppressions, broad `except:` swallowing, CI workflow weakening (`continue-on-error: true`, `|| true`, `--passWithNoTests`), and PR edits to `testwash.toml` or `.testwash-baseline.json`

Why no LLM? Because a CI gate should be fast, deterministic, and cheap to audit. It has zero network dependencies, never executes repo code, and runs in milliseconds per PR.

Reproducible benchmark (`v0.13.0`, 37 SHA-256-pinned patches: 10 checked-in adversarial + 27 unique real merged OSS PRs): `100.0%` recall (11/11), `91.7%` precision (`TP=11, FN=0, FP=1, TN=25`), `3.8%` false-positive rate (1/26 clean real PRs: `gin-gonic/gin#5015`), and `10.26 ms` p50 / `67.42 ms` p95 / `113.22 ms` max latency including process spawn (`benchmarks/manifest.json`).

Outputs: `text`, `json`, `sarif` (v2.1.0), standalone offline `html` (zero JS, strict CSP), PR-ready `markdown`, and `--format hook` (single-line `allow`/`block` JSON for AI agent hooks). There is also a line-number-independent baseline/ratchet mode (`--baseline` / `--write-baseline`) so legacy repos can block *new* test weakening without fixing old skips first.

Honest limitations:

- It is a static diff guardrail, not a test runner or proof of runtime correctness.
- Cross-file/import alias tracking (e.g., importing a `skip` helper from another module) is not resolved yet.
- Non-trivial assertion rewrites (e.g., `assert x == 1` to `assert x > 0`) show up as removed assertions rather than paired weakenings.
- Legitimate changes like a justified conditional `skipif` can still emit a warning for human review.

Try it without a git repo: `testwash --demo`

Install via checksum-verified script (`scripts/install.sh` / `scripts/install.ps1`), `cargo install testwash`, or the GitHub Action. All release artifacts ship with SHA256 checksums and GitHub/Sigstore build provenance attestations.

Repo: https://github.com/Echolonius/testwash

---

## 2. `r/rust`

**Title:** `testwash: a zero-LLM, tree-sitter diff gate for catching weakened tests in Rust, Python, TS/JS, Go, Java, C#, and CI YAML`

**Body:**

I built `testwash`, a small Rust CLI that parses `git diff` hunks with `tree-sitter` and flags test weakening (deleted tests, added skips/ignores, weakened assertions, tautologies, suppressions, and CI workflow bypasses) across Rust, Python, TS/JS, Go, Java (JUnit), C#/.NET (xUnit/NUnit/MSTest), and `.github/workflows/*.yml`.

A few implementation details that might be interesting here:

- **Diff-side AST parsing instead of regexes:** String literals, docstrings, comments, and reformatted/moved tests should not trigger false positives. It tracks remaining hunk line counts (`old_rem`/`new_rem`) and decodes C-style quoted git paths so diff body lines starting with `--- `/`+++ ` cannot hijack file headers.
- **Same-subject cancellation without self-comparison loopholes:** Legitimate updates like `assert_eq!(add(2, 2), 5)` → `assert_eq!(add(2, 2), 4)` cancel cleanly, while `assert_eq!(x, x)`, `expect(x).not.toBe(x)`, `assert x == y or True`, and `assert.Equal(t, "ok", "ok")` are rejected.
- **Deterministic parallel execution:** Ordered `BTreeMap` matching and total sort order, verified across 16 threads in `tests/rigor.rs`.
- **Rust-specific checks:** Handles `#[test]`, `#[tokio::test]`, `#[*::test]`, `#[rstest]`, bare/empty `#[ignore = ""]`, `#[cfg_attr(..., ignore)]`, `#[cfg(all(false))]`/`#[cfg(any(false))]`/`#[cfg(not(all()))]`, qualified assertion macros (`std::assert_eq!`, `pretty_assertions::assert_eq!`), and gates removed-assertion checks to test scope so deleting `assert_eq!` in production code doesn't false-positive.
- **Minimal dependency & trust footprint:** Only `anyhow`, `clap`, `serde`, `serde_json`, `toml`, and `tree-sitter*` — zero HTTP/socket crates. `TRANSPARENCY.md` maps each guarantee directly to its source file. Releases include `SHA256SUMS.txt` and `actions/attest-build-provenance` (Sigstore) attestations.

Benchmark (`v0.13.0`, 37 SHA-256-pinned patches: 10 adversarial + 27 unique real merged OSS PRs, `6.88 MB` Windows GNU release binary): `100.0%` recall (11/11), `91.7%` precision (`TP=11, FN=0, FP=1, TN=25`), `3.8%` FP rate (1/26 clean PRs: `gin-gonic/gin#5015`), `10.26 ms` p50 / `67.42 ms` p95 / `113.22 ms` max latency including process spawn. Reproducible via `benchmarks/run.py` + `benchmarks/manifest.json`.

If you try it on a real repo and hit a false positive (especially on macro-heavy Rust test crates or custom test helpers), I'd really appreciate an issue with the minimal diff snippet.

- Repo: https://github.com/Echolonius/testwash
- Install: `cargo install testwash`
- Quick check: `testwash --demo` or `testwash --base origin/main --head HEAD`

---

## 3. `r/devops` / `r/programming`

**Title:** `I built a deterministic CI & AI-agent hook that catches weakened tests and bypassed GitHub Actions in git diffs`

**Body:**

One recurring failure mode with automated PRs (and busy teams) is "green CI by weakening the gate": skipping a flaky test, flipping an assertion to `toBeDefined()`, deleting a test file, or adding `continue-on-error: true` / `|| true` / `--passWithNoTests` to CI.

`testwash` is an MIT-licensed, single-binary Rust tool (no LLM, no network calls, no runtime dependencies) built to drop into both CI pipelines and AI coding agent hooks.

What makes it practical for existing repos:

- **GitHub Action with checksum verification:** `action.yml` verifies `SHA256SUMS.txt` before extracting/running the binary, supports `sarif` (for Code Scanning), `markdown` (for PR comments), `html` (standalone offline, zero JS, strict CSP), `json`, and `hook`.
- **Tamper detection:** Flags PR edits to `testwash.toml` or `.testwash-baseline.json` (`diff/policy-modified`), and inline `testwash:allow` comments cannot suppress policy or truncation warnings.
- **Baseline / ratchet mode:** Run `--write-baseline` once on a legacy repo, then `--baseline` in CI to block *only new* test weakening while reporting the existing baselined count visibly in every output format.
- **Agent hook integration (`--format hook`):** Emits a single-line JSON decision (`allow` / `block`) matching the exit code (`0` clean, `1` findings, `2` error), ready to wire into Claude Code hooks, Codex `AGENTS.md`, or `.pre-commit-hooks.yaml` (`testwash --staged`).
- **CI workflow checks:** Catches `continue-on-error: true`/`yes`/`${{ true }}`, `if: false`/`0`/`${{ !true }}`, `|| true`, `|| exit 0`, `; :`, `set +e`, `set +o errexit`, `|| return 0`, and test no-op flags (`--passWithNoTests`, `--collect-only`, `--no-run`, `go test -run ^$`), including quote-aware `#` stripping so `echo "step #1" && pytest || true` doesn't slip through.

Benchmark (`v0.13.0`, 37 SHA-256-pinned patches: 10 adversarial + 27 unique real merged OSS PRs, `6.88 MB` Windows GNU release binary): `100.0%` recall (11/11), `91.7%` precision (`TP=11, FN=0, FP=1, TN=25`), `3.8%` FP rate (1/26 clean PRs: `gin-gonic/gin#5015`), `10.26 ms` p50 / `67.42 ms` p95 / `113.22 ms` max latency including process spawn. Reproducible via `benchmarks/run.py` + `benchmarks/manifest.json`.

Caveats: It's a static diff check (not a substitute for running your test suite or coverage), cross-file alias tracking isn't implemented yet, and conditional skips can still surface as warnings for review.

- Repo: https://github.com/Echolonius/testwash
- Try locally: `testwash --demo`
- Check provenance: `gh attestation verify <archive> --owner Echolonius`
