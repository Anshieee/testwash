# testwash Roadmap

`testwash` aims to stay **small, blazing fast, deterministic, zero-LLM, and effortless to audit** — while growing into a CI integrity gate that both solo maintainers and large engineering organizations can rely on.

---

## Shipped (v0.1 – v0.14.1)

- Standalone Rust binary (`~6.8 MB`) with **0 runtime dependencies**, **~4–19 ms** typical PR latency.
- **6 languages + CI YAML:** Rust, Python, TypeScript/JavaScript, Go, Java, C#/.NET, and `.github/workflows/*.yml`.
- **32 toggleable rules** (including `strict` tautology & empty-test checks, broad `except`, loosened tolerances, JS alias tracking, Java/C# skip-edit hardening, deleted-file noise reduction, CI workflow weakening, `diff/policy-modified`, and `diff/line-truncated`).
- **Reproducible benchmark corpus:** 60-patch manifest ([`benchmarks/manifest.json`](benchmarks/manifest.json)) — 14 checked-in adversarial patches across all 6 languages (**14/14 caught, 4.12 ms p50**) + 46 SHA-256-pinned real merged OSS PRs.
- **Profiles & customization:** `--profile fast | standard | strict`, `testwash.toml`, wildcards, globs, thresholds, report-only mode, baseline/ratchet mode (`--baseline` / `--write-baseline`), inline `testwash:allow` with visible `suppressed` counts (policy/truncation rules cannot be silenced inline).
- **Outputs:** `text`, `json`, `sarif` (v2.1.0), standalone zero-JS strict-CSP `html`, PR-ready `markdown`, single-line agent `hook`, `--stats`, and an auto-generated `docs/report-preview.svg` checked in CI.
- **Install & workflow integrations:** one-line checksum-verified installers (`scripts/install.sh`, `scripts/install.ps1`), `.pre-commit-hooks.yaml` (`--staged`), and composite GitHub Action (`action.yml`).
- **Multi-OS CI & supply-chain trust:** multi-OS CI matrix, SHA256 checksums, signed Sigstore/GitHub build provenance attestations, automated GitHub + `crates.io` releases, 16-thread byte-determinism tests, deterministic fuzz/invariant tests, and [`TRANSPARENCY.md`](TRANSPARENCY.md).

---

## Near-Term (2027 Q1–Q2)

- **Package manager wrappers:** Homebrew tap, npm (`npx`), PyPI (`uvx`/`pipx`), and minimal OCI container image distributing the same checksum-verified binary.
- **Additional language analyzers:** Ruby and PHP — each isolated in `src/analyzer/<lang>.rs`.
- **Deeper deterministic checks:** widened matchers (`==` → `>`, `toBe` → `toBeGreaterThan`), mocked-out subjects under test, and cross-file/import alias tracking in TS/JS and Python.
- **Continued benchmark growth:** add real-world PRs whenever a bug or false positive turns up in the wild.

---

## Long-Term Enterprise Goals (v1.0+)

These are deliberate, multi-month investments that make `testwash` trustworthy for major organizations without sacrificing its zero-bloat core:

1. **Org-Wide Policy Packs & Baseline/Ratchet Mode**
   - Shared central `testwash.toml` inheritance across dozens or hundreds of repositories.
   - Optional baseline mode: enforce zero *new* test weakening on legacy codebases while gradually burning down old skips/ignores.
2. **Signed Checksum / Provenance & Reproducible Builds**
   - Build-provenance attestations (Sigstore / SLSA) on every release binary so security teams can cryptographically verify exact build origin.
   - Pin-friendly Docker/OCI minimal scratch image for air-gapped CI runners.
3. **Deeper Static Semantic Checks (Still Deterministic, Zero LLM)**
   - Cross-file/import alias tracking in TS/JS and Python.
   - Detect mocked-out subjects under test (e.g., replacing a real call with a stub returning a hardcoded value) and widened matchers (`toBe` → `toBeGreaterThan`, `==` → `in`).
4. **Optional Opt-In Verification Tier (`testwash verify`)**
   - Completely separate from the default ~15 ms static gate: optionally run *only the changed tests* against `base` vs `head` inside an isolated runner to prove a regression test fails before the fix and passes after.
5. **Developer Workflow Integrations**
   - First-class `pre-commit` hook definition (`.pre-commit-hooks.yaml`).
   - Homebrew tap (`brew install`) and npm/PyPI thin wrapper packages distributing the same checksum-verified binary.
   - Optional SARIF / Code Scanning deep links and clean editor diagnostics.
6. **Public Stability Contract & SemVer Guarantees**
   - Versioned JSON/SARIF schemas and documented rule-deprecation policy so enterprise CI pipelines never break unexpectedly on minor upgrades.
