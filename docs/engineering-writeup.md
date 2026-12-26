# Catching Weakened Tests in Milliseconds Without an LLM

When you let coding agents (or rushed humans) edit both production code and tests, the failure mode isn't always a broken build. It's a green build where a test was quietly deleted, skipped, or loosened so the suite passes anyway.

`testwash` is a small, single-binary Rust CLI and GitHub Action that parses `git diff` hunks with `tree-sitter` to catch weakened tests in milliseconds — with zero LLM calls, zero network access, and zero runtime dependencies.

## What it checks

Across Rust, Python, TypeScript/JavaScript, Go, Java, C#/.NET, Ruby, PHP, and GitHub Actions YAML:

- Deleted tests and renamed test files that drop out of test discovery
- Added skips, ignores, `.only`, `.todo`, `markTestSkipped`, and lint/type suppressions
- Weakened or removed assertions (including self-comparison decoys like `assertEquals(200, 200)` and widened matchers like `assert status == 200` -> `assert status > 0`)
- Broad `except` handlers and loosened numeric tolerances (`pytest.approx` `rel=`/`abs=`)
- CI workflow weakenings (`continue-on-error: true`, `|| true`, `set +e`)
- Policy tampering (`testwash.toml` / baseline edits cannot be silenced with inline `testwash:allow` comments)

Because it parses ASTs instead of running regexes over diff lines, string literals, docstrings, comments, and moved/reformatted tests don't trigger false positives.

## Real-world benchmarks & tradeoffs

Every benchmark entry is SHA-256 pinned in [`benchmarks/manifest.json`](../benchmarks/manifest.json):

- **Adversarial suite (14 checked-in patches across Rust, Python, TS/JS, Go, Java, C#, CI, and policy):** 14/14 caught (`100.0%` recall, `100.0%` precision, **4.12 ms p50 / 5.76 ms p95**).
- **Baseline real-world OSS audit (`v0.13.0`, 27 merged PRs):**
  - `clap-rs/clap` (Rust): 0/5 false positives
  - `pytest-dev/pytest` (Python): 0/5 false positives
  - `vitest-dev/vitest` (TS): 0/5 false positives
  - `cli/cli` (Go): 5/5 clean + 1 real weakening PR (`#15428`) caught
  - `gin-gonic/gin` (Go): 5/6 clean (1 refactor flag on `#5015`)
- **Large-repo audit (`v0.14.1`, 29 merged PRs):**
  - `junit-team/junit5` (Java): 0/5 false positives
  - `dotnet/aspnetcore` (C#): 0/5 false positives
  - `dotnet/runtime` (C#): 0/4 false positives
  - `tokio-rs/tokio` (Rust): 0/5 false positives
  - `django/django` (Python): 0/5 false positives
  - `google/guava` (Java): 4/5 clean (1 conservative refactor flag on `#9061`, where `delegateString.hashCode()` was refactored to `hashCode()`)

## Hard lesson: skip-edit cancellation

When auditing `xunit/xunit#3598`, editing an existing `[Fact(DisplayName = ..., Skip = "maybe?")]` attribute to add `DisableParallelization = true` fired a false positive. Keying skip attributes naively on just the attribute name (`Fact`) fixed that — but a self-review caught a bypass: un-skipping `TestA` could hide newly skipping `TestB` in the same diff.

The fix:

- **C#** keys skip attributes on `(attribute_name, Skip=...)`.
- **Java** keys skip annotations on `(annotation_name, method_name)` when the enclosing method is visible, falling back to `(annotation_name, annotation_arg)`.
- **JS/TS** already keys skips on `callee(first_arg)`.

## Honest limitations

- Conservative refactor flags happen occasionally (like `guava#9061` and `gin#5015`). We prefer a rare loud flag over letting arbitrary `assertEquals(a, b)` -> `assertEquals(c, d)` swaps sneak past.
- Repo-specific dynamic skip registries (like Django's `django_test_skips` dictionary in `oracle/features.py`) aren't parsed as skip annotations.
- `testwash` is a static diff guardrail — it does not execute your tests.

## Try it in 10 seconds

```bash
# Built-in offline demo
testwash --demo

# Standalone zero-JS HTML report
testwash --demo --format html --output report.html

# CI / agent hook mode
testwash --staged --format hook
```

Repo: https://github.com/Echolonius/testwash (MIT licensed, SHA-256 + Sigstore build provenance attestations on every release).
