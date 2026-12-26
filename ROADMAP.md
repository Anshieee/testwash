# testwash Roadmap

`testwash` aims to stay **small, blazing fast, deterministic, zero-LLM, and effortless to audit** — while growing into a CI integrity gate that both solo maintainers and large engineering organizations can rely on.

---

## Shipped (v0.1 – v0.5)

- Standalone Rust binary (`6.68 MB`) with **0 runtime dependencies**, **~9–19 ms** per typical PR across 30 real merged PRs.
- **4 languages + CI YAML:** Rust, Python, TypeScript/JavaScript, Go, and `.github/workflows/*.yml`.
- **23 toggleable rules** (including `strict` tautology checks, broad `except`, loosened tolerances, JS alias tracking, and CI workflow weakening).
- **Profiles & customization:** `--profile fast | standard | strict`, `testwash.toml`, wildcards, globs, thresholds, report-only mode, inline `testwash:allow` with visible `suppressed` counts.
- **Outputs:** `text`, `json`, `sarif` (v2.1.0), standalone zero-JS strict-CSP `html`, and PR-ready `markdown`.
- **Supply-chain trust:** SHA256 checksums, automated GitHub + `crates.io` releases, 16-thread byte-determinism tests, and [`TRANSPARENCY.md`](TRANSPARENCY.md).

---

## Near-Term (v0.6 – v0.8)

- **Empty/hollow test body detection** (`deep/empty-test-body` in `--profile strict`).
- **One-line checksum-verified installers** (`scripts/install.sh`, `scripts/install.ps1`) for non-Rust users.
- **PR-comment workflow recipe** using `--format markdown` with sticky comment updates (no spam).
- **Community language analyzers:** Java (`#1`), C# / .NET (`#3`), Ruby, and PHP — each isolated in `src/analyzer/<lang>.rs`.
- **More real-world benchmark corpora:** measure precision/recall across 100+ historical PRs per language and track regression metrics on every release.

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
