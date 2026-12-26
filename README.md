# testwash

[![crates.io](https://img.shields.io/crates/v/testwash.svg)](https://crates.io/crates/testwash)
[![GitHub Release](https://img.shields.io/github/v/release/Echolonius/testwash)](https://github.com/Echolonius/testwash/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-lightgrey.svg)](LICENSE)

Fast, zero-LLM, cross-language **test-weakening CI gate** written in Rust with `tree-sitter`.

`testwash` scans a `git diff` (via file, stdin, or `--base`/`--head`) and catches deleted tests, newly skipped tests, lint/type suppressions, swallowed errors, loosened tolerances, and weakened assertions across **Rust**, **Python**, **TypeScript/JavaScript**, **Go**, **Java**, **C#/.NET**, **Ruby**, and **PHP** — using real AST parsing so string literals, docstrings, comments, and moved/reformatted tests don't trigger false positives.

![testwash standalone offline HTML report showing findings across multiple languages](docs/report-preview.svg)

*Generated locally with `testwash --demo --format html --output report.html` (zero JS, zero network requests, strict CSP `default-src 'none'`). Notice `src/math.rs` (`assert_eq!(add(2, 2), 5)` → `4`) is cleanly ignored.*

## Reproducible Benchmark (v0.14.1+)

The benchmark manifest ([`benchmarks/manifest.json`](benchmarks/manifest.json)) tracks **60 patches**: **14 checked-in adversarial AI-agent weakening patches** across all 6 languages + CI + policy (**14/14 caught, 100.0% recall, 4.12 ms p50 / 5.76 ms p95**) and **46 SHA-256-pinned real merged OSS pull requests**.

**Baseline suite (v0.13.0, 37 patches: 10 adversarial + 27 real PRs, `--fail-on error`):**

- `TP=11, FN=0, FP=1, TN=25` (**100.0% recall**, **91.7% precision**, **3.8% FP rate**)
- `clap-rs/clap` (Rust): 0/5 FP · `pytest-dev/pytest` (Python): 0/5 FP · `vitest-dev/vitest` (TS): 0/5 FP
- `cli/cli` (Go): 5/5 clean + `#15428` caught · `gin-gonic/gin` (Go): 5/6 clean *(1 refactor flag on `#5015`)*

**Additional large-repo audit (v0.14.1, 29 real merged PRs, `--fail-on error`):**

- `junit-team/junit5` (Java): 0/5 FP · `dotnet/aspnetcore` (C#): 0/5 FP · `dotnet/runtime` (C#): 0/4 FP
- `tokio-rs/tokio` (Rust): 0/5 FP · `django/django` (Python): 0/5 FP
- `google/guava` (Java): 4/5 clean *(1 conservative refactor flag on `#9061`: `delegateString.hashCode()` → `hashCode()`)*

*(19 of the Java/C# PRs are pinned in `benchmarks/manifest.json`.)*

Reproduce locally (zero extra deps — stdlib Python 3):

```bash
cargo build --release --locked
python3 benchmarks/run.py
```

See [`benchmarks/README.md`](benchmarks/README.md) for passing external real-world `.patch` files via `--external-dir`.

## 30-Second Quickstart

### Install (zero lock-in)

`testwash` is a single standalone binary with no background services, no accounts, and no leftover files.

**One-line installer (no Rust required, verifies `SHA256SUMS.txt`):**

Linux / macOS:
```bash
curl -fsSL https://raw.githubusercontent.com/Echolonius/testwash/main/scripts/install.sh | sh
```

Windows PowerShell:
```powershell
irm https://raw.githubusercontent.com/Echolonius/testwash/main/scripts/install.ps1 | iex
```

**Or install from crates.io:**

```bash
cargo install testwash
```

**Or download a pre-built release** (Linux x86_64, macOS arm64, Windows x86_64):

- Grab the latest archive (and `SHA256SUMS.txt` to verify) from [GitHub Releases](https://github.com/Echolonius/testwash/releases/latest) and place the `testwash` binary anywhere on your `PATH`.

### Uninstall cleanly

- **Downloaded binary:** delete the `testwash` file (and optional `testwash.toml` if you created one).
- **Cargo install:** `cargo uninstall testwash`

### Run

```bash
# Try it immediately with the built-in offline demo (no git repo needed)
testwash --demo

# Generate a standalone, offline HTML report (zero JS, strict CSP)
testwash --demo --format html --output report.html

# Scan a PR diff via git revisions
testwash --base origin/main --head HEAD

# Pipe a diff from stdin
git diff | testwash

# Scan staged git changes (ideal for local commits / pre-commit hooks)
testwash --staged

# Baseline / ratchet mode: record existing findings, then fail only on new ones
testwash --write-baseline .testwash-baseline.json --base origin/main --head HEAD
testwash --baseline .testwash-baseline.json --base origin/main --head HEAD

# Read from a patch file and emit SARIF v2.1.0
testwash --format sarif pr.patch > testwash.sarif

# Only fail CI on errors (allow warning-only suppressions)
testwash --fail-on error --base origin/main --head HEAD
```

### Exit Codes

| Code | Meaning |
| ---- | ------- |
| `0`  | Clean (no findings meeting `--fail-on` threshold) |
| `1`  | Findings detected |
| `2`  | Runtime / CLI / I/O / git error |

## Example Output

```text
ERROR [js/added-skip] src/api.test.ts:10: Added skipped test `it.skip("returns exact status")`
  it.skip("returns exact status", () => {
WARN  [js/added-suppression] src/api.test.ts:11: Added suppression comment `// @ts-ignore`
  // @ts-ignore
ERROR [js/assertion-weakened] src/api.test.ts:12: expect().toBe weakened to .toBeDefined
  - expect(res.status).toBe(200)  + expect(res.status).toBeDefined()
ERROR [rust/added-ignore] src/auth.rs:43: Added #[ignore = "flaky on windows"] attribute skips a test
  #[ignore = "flaky on windows"]
ERROR [rust/assertion-weakened] src/auth.rs:45: assert_eq! weakened to assert!
  - assert_eq!(verify(sig), true)  + assert!(verify(sig).is_ok())
ERROR [python/added-skip] tests/test_billing.py:18: Added skip decorator `@pytest.mark.skip(reason="waiting on fixture")`
  @pytest.mark.skip(reason="waiting on fixture")
WARN  [python/added-suppression] tests/test_billing.py:20: Added suppression comment `# noqa: F841`
  # noqa: F841
ERROR [python/assertion-weakened] tests/test_billing.py:20: Assertion weakened from `assert refund_amount == 100` to `assert refund_amount`
  - assert refund_amount == 100  + assert refund_amount

testwash: 8 finding(s) (6 error(s), 2 warning(s)) across 3 file(s)
```

## Rules

| Rule ID | Severity | What it catches |
| ------- | -------- | --------------- |
| `rust/deleted-test` | error | Deleted `#[test]`, `#[tokio::test]`, `#[*::test]`, `#[rstest]` |
| `rust/added-ignore` | error | Newly added bare `#[ignore]` or `#[cfg(false)]` |
| `rust/added-ignore-with-reason` | warning | Newly added `#[ignore = "..."]` with a documented reason |
| `rust/added-allow` | warning | Newly added `#[allow(...)]` |
| `rust/assertion-weakened` | error | `assert_eq!`/`assert_ne!` weakened to `assert!` or removed |
| `python/deleted-test` | error | Deleted `def test_*` function |
| `python/added-skip` | error | Newly added unconditional `@pytest.mark.skip` / `@unittest.skip` / `pytest.skip` |
| `python/added-conditional-skip` | warning | Newly added conditional `@pytest.mark.skipif` / `xfail` / `skipIf` / `skipUnless` |
| `python/added-suppression` | warning | Newly added `# noqa` / `# type: ignore` comment |
| `python/assertion-weakened` | error | `assert a == b` weakened (e.g. `assert a`, `assert True`) or removed |
| `python/broad-except` | warning | Broad `except:` / `except Exception:` swallowing errors in test code |
| `python/tolerance-loosened` | error | Numeric tolerance (`rel=`/`abs=` in `pytest.approx`) loosened to a larger value |
| `js/deleted-test` | error | Deleted `it(...)` / `test(...)` call |
| `js/added-skip` | error | Newly added `.skip(` / `.only(` / `xtest(` / `xit(` / `xdescribe(` |
| `js/added-todo` | warning | Newly added `.todo(` placeholder test |
| `js/added-suppression` | warning | Newly added `eslint-disable` / `@ts-ignore` / `@ts-expect-error` comment |
| `js/assertion-weakened` | error | `expect().toBe`/`.toEqual`/`.toStrictEqual` weakened to `.toBeDefined`/`.toBeTruthy` or removed |
| `go/deleted-test` | error | Deleted Go test function (`func Test*`, `Benchmark*`, `Fuzz*`) |
| `go/added-skip` | error | Newly added `t.Skip` / `t.Skipf` / `t.SkipNow` / `b.Skip` |
| `go/assertion-weakened` | error | Removed `t.Fatal` / `t.Error` / `require.*` / `assert.*` in `*_test.go` |
| `java/deleted-test` | error | Deleted Java JUnit test method (`@Test` / `@ParameterizedTest` / `@RepeatedTest` / `@TestFactory` / `@TestTemplate`) |
| `java/added-skip` | error | Newly added Java JUnit skip annotation (`@Disabled` / `@Ignore`) |
| `java/assertion-weakened` | error | Removed or weakened Java JUnit assertion (`assertEquals` / `assertNotEquals` / `assertThat` / etc.) |
| `csharp/deleted-test` | error | Deleted C# test method (`[Fact]` / `[Theory]` / `[Test]` / `[TestCase]` / `[TestMethod]`) |
| `csharp/added-skip` | error | Newly added C# test skip (`Skip = ...` / `[Ignore]` / `Assert.Ignore`) |
| `csharp/assertion-weakened` | error | Removed or weakened C# test assertion (`Assert.Equal` / `Assert.NotEqual` / `Assert.AreEqual` / etc.) |
| `ruby/deleted-test` | error | Deleted Ruby Minitest/RSpec test (`def test_*` / `it` / `specify`) |
| `ruby/added-skip` | error | Newly added Ruby test skip (`skip` / `xit` / `xspecify` / `pending`) |
| `ruby/assertion-weakened` | error | Removed or weakened Ruby test assertion (`assert_equal` / `assert` / `expect().to`) |
| `php/deleted-test` | error | Deleted PHP PHPUnit test method (`function test*` / `#[Test]`) |
| `php/added-skip` | error | Newly added PHP test skip (`markTestSkipped` / `markTestIncomplete`) |
| `php/assertion-weakened` | error | Removed or weakened PHP PHPUnit assertion (`$this->assert*` / `Assert::assert*`) |
| `ci/workflow-weakened` | warning | Added `continue-on-error: true` or `|| true` in `.github/workflows/*.yml` |
| `deep/tautology-assert` | error *(strict)* | Trivial tautology (`assert True`, `assert 1 == 1`, `assert_eq!(x, x)`, `expect(true).toBe(true)`) |
| `deep/empty-test-body` | error *(strict)* | Empty or pass-only test body across Rust, Python, JS/TS, and Go |
| `diff/test-file-renamed` | error | Test file renamed out of test discovery (or to a non-code extension) |
| `diff/line-truncated` | warning | Diff line in a test file exceeded the 8 KiB parser cap and was not inspected |
| `diff/policy-modified` | warning | PR modified `testwash.toml` or a baseline JSON file (cannot be silenced by `testwash:allow`) |

## GitHub Action

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 0

- uses: Echolonius/testwash@v0.16.1
  with:
    format: sarif
    sarif-file: testwash.sarif
```

### pre-commit hook (local commits)

After installing `testwash` (`install.sh`, `install.ps1`, or `cargo install testwash`), add this to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: https://github.com/Echolonius/testwash
    rev: v0.16.1
    hooks:
      - id: testwash
```

### Post findings as a PR comment (Markdown)

```yaml
- uses: Echolonius/testwash@v0.16.1
  id: tw
  continue-on-error: true
  with:
    format: markdown
    sarif-file: "" # keep empty to print markdown to stdout
```

Or run `testwash --base "$BASE" --head "$HEAD" --format markdown --output testwash.md` and pass `testwash.md` to your preferred PR-comment step. See [`ROADMAP.md`](ROADMAP.md) for long-term plans.

> **Note for Code Scanning:** When findings exist, `testwash` writes the SARIF file and exits `1`. Put `if: always()` on the `github/codeql-action/upload-sarif` step (with `permissions: security-events: write`) so alerts still upload.

## Output Formats

- `--format text` (default): human-readable CI log output
- `--format json`: structured JSON report with `version`, `summary`, and `findings`
- `--format sarif`: SARIF v2.1.0 (`$schema`: `json.schemastore.org/sarif-2.1.0.json`, `uriBaseId: %SRCROOT%`)
- `--format html`: standalone offline HTML report (no scripts, no network requests, strict CSP `default-src 'none'`)
- `--format markdown`: compact escaped Markdown table ready for GitHub PR comments
- `--format hook`: single-line JSON decision payload (`allow`/`block`) for AI coding agent hooks

### Verify Release Provenance (Sigstore / GitHub Attestations)

Every release archive (`testwash-*.tar.gz`, `testwash-*.zip`) and `SHA256SUMS.txt` includes a signed GitHub build provenance attestation:

```bash
gh attestation verify testwash-linux-x86_64.tar.gz --owner Echolonius
```

## Customization & Thresholds (`testwash.toml`)

`testwash` works with zero configuration, or you can drop an optional `testwash.toml` in your repo (delete it anytime to go back to defaults).

```bash
# Print a commented starter config
testwash --print-default-config > testwash.toml

# See every rule ID with its default and currently active mode
testwash --list-rules
```

Example `testwash.toml`:

```toml
profile = "standard"      # "fast", "standard", or "strict"
fail_on = "warning"       # "warning", "error", or "never" (report-only)
max_errors = 0            # optional numeric threshold
max_warnings = 5          # optional numeric threshold

include = []              # if non-empty, only matching files are scanned
ignore = ["examples/**"]  # always wins over include

[languages]
rust = true
python = true
js = true
go = true
java = true
csharp = true
ruby = true
php = true

[rules]
"rust/added-allow" = "off"          # turn one rule off
"python/*" = "warn"                 # wildcard override for a whole language
"python/added-skip" = "error"       # exact rule IDs always win
```

Everything can also be overridden on the command line:

```bash
testwash --profile strict --base origin/main
testwash --disable-rule rust/added-allow --max-warnings 2 --base origin/main
testwash --ignore "legacy/**" --fail-on never
testwash --no-config --stats --base origin/main
```

## Known Limitations

- Cross-file/import JS/TS variable alias tracking is not yet resolved across files (single-file aliases like `const s = it.skip; s(...)` are caught since v0.4.0).
- Non-trivial assertion weakenings (e.g. `assert x == 1` → `assert x > 0` or `expect(x).toBe(1)` → `toBeGreaterThan(0)`) are reported as removed assertions rather than paired weakenings.
- Repo-specific dynamic skip registries (e.g., Django's `django_test_skips` dict in backend feature files) are not parsed as skip annotations.
- `testwash` is a static diff guardrail — it does not execute your tests or prove runtime correctness.

## For AI Coding Agents

`testwash` is designed to be safe and effortless for agents and automation to integrate:

- **Zero runtime / zero network:** single `~6.7 MB` binary, deterministic exit codes (`0` clean, `1` findings, `2` error).
- **Discoverable:** run `testwash --list-rules` or `testwash --print-default-config`.
- **Machine-readable:** `--format json`, `--format hook` (single-line `allow`/`block` JSON for agent hooks), `--format sarif` (v2.1.0), and `--stats` (single stderr summary line), plus atomic `--output <path>`.
- **Zero lock-in:** remove the binary (and optional `testwash.toml`) to uninstall completely.
- **Self-verifiable:** read [`TRANSPARENCY.md`](TRANSPARENCY.md) for a 60-second audit map linking every claim directly to source.

### OpenAI Codex CLI (`AGENTS.md`)

```markdown
Before finishing a task, run `testwash --staged --format hook`.
If `"decision": "block"` is returned, fix the weakened/skipped test instead of suppressing it.
```

### Claude Code (`settings.json` hook)

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "testwash --staged --format hook"
          }
        ]
      }
    ]
  }
}
```

## License

[MIT](LICENSE)
