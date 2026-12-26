# testwash Project Status & Handoff Log

Last updated: **2026-12-26**

This file is the single source of truth for any new conversation, collaborator, or fresh agent session picking up `Echolonius/testwash`. See [`docs/OPERATIONS.md`](OPERATIONS.md) for the maintenance playbook and release checklist.

## Snapshot

- **Latest tag:** `v0.16.1` (includes `diff/snapshot-modified`, `diff/test-file-deleted`, test-runner config weakening checks, 8 `njeybe/nativ#126` bypass fixes, plus `v0.16.0`'s `diff/policy-weakened`, `--receipt`, streaming SHA-256, and Ruby/PHP real-PR audit)
- **Languages (8 + CI YAML):** Rust, Python, TypeScript/JavaScript, Go, Java, C#/.NET, Ruby, PHP, `.github/workflows/*.yml`
- **Rules:** 41 toggleable rules across `fast` / `standard` / `strict` profiles
- **Local tests:** 83/83 passing (10 unit + 11 config + 20 integration + 42 rigor), `clippy -D warnings` clean, `fmt` clean
- **GitHub repo settings:** Discussions enabled (`has_discussions: true`), 18 search topics set
- **GitHub traction (as of 2026-12-26):** 0 stars, 0 forks, 0 watchers, 0 open issues, 0 recorded 14-day views/clones

## Distribution Readiness

- **crates.io:** live (`cargo install testwash`)
- **GitHub Releases:** 4 targets (`linux-x86_64`, `linux-aarch64`, `macos-arm64`, `windows-x86_64`) + `SHA256SUMS.txt` + Sigstore build provenance attestations
- **Install scripts:** `scripts/install.sh`, `scripts/install.ps1`
- **Docker / OCI:** [`Dockerfile`](../Dockerfile) + `.dockerignore` (minimal distroless, non-root)
- **Homebrew:** [`Formula/testwash.rb`](../Formula/testwash.rb) (currently pinned to `v0.14.1` checksums — bump to `v0.15.0` once `v0.15.0` publishes)
- **npm wrapper:** [`wrappers/npm/`](../wrappers/npm/) (ready to publish to npmjs)
- **PyPI wrapper:** [`wrappers/pypi/`](../wrappers/pypi/) (ready to publish to PyPI)
- **Pre-commit & GitHub Action:** `.pre-commit-hooks.yaml`, `action.yml`

## Verified Audit History (Real Merged OSS PRs)

Total real merged OSS PRs audited across sessions: **76+** across 15 major repos.

| Version | Repos audited | Result (`--fail-on error`) | Notes |
| --- | --- | --- | --- |
| `v0.13.0` | `clap-rs/clap` (5), `pytest-dev/pytest` (5), `vitest-dev/vitest` (5), `cli/cli` (6), `gin-gonic/gin` (6) | 25/26 clean PRs clean; `cli#15428` real weakening caught; `gin#5015` refactor flag | Pinned in `benchmarks/manifest.json` |
| `v0.14.0` | `junit-team/junit5` (5), `spring-projects/spring-boot` (5), `dotnet/runtime` (7), `xunit/xunit` (8) | 24/25 clean; `xunit#3598` reduced `149` -> `50` findings after `v0.14.1` fix | Caught C# skip-edit FP & deleted-file assertion noise |
| `v0.14.1` | `google/guava` (5), `junit-team/junit5` (5), `dotnet/aspnetcore` (5), `dotnet/runtime` (4), `tokio-rs/tokio` (5), `django/django` (5) | 28/29 clean; `guava#9061` conservative refactor flag | `django#22462` uses dynamic `django_test_skips` dict (documented limitation); 19 Java/C# PRs pinned in manifest |
| `v0.15.0` | `rails/rails` (5), `rspec/rspec-core` (5), `laravel/framework` (5), `symfony/symfony` (5) | 19/20 clean; `rspec-core#3114` genuinely caught (*"Relax constraint for Ruby 3.4.0"*) | **0 false positives** on first run of Ruby & PHP analyzers |
| `v0.16.0` | `rubocop/rubocop` (10), `sebastianbergmann/phpunit` (4), `laravel/framework` (6) | 19/20 clean; `laravel/framework#63076` genuinely caught (`$this->markTestSkipped`) | **0 false positives**; all 20 pinned in `benchmarks/manifest.json` (80 total) |

**Adversarial suite (`benchmarks/manifest.json`):** 14/14 checked-in patches caught (**100.0% recall, 100.0% precision, 4.11 ms p50 / 4.72 ms p95**).

## Curated Directory Eligibility Notes

- **`analysis-tools-dev/static-analysis`** (checked 2026-12-26): requires **6 months public age**, **>= 20 GitHub stars**, and **> 1 human contributor** (bots excluded). **Do not submit yet** — their CI bot auto-closes ineligible PRs.

## Prioritized Next Steps

1. Confirm `Release | v0.15.0` ([run 51978809017](https://github.com/Echolonius/testwash/actions/runs/51978809017)) finishes (rerun `macos-latest` if cancelled), then update `Formula/testwash.rb` to `0.15.0` checksums.
2. Publish [`docs/engineering-writeup.md`](engineering-writeup.md) on **Show HN**, **dev.to**, or the weekly `r/rust` *"What's Everyone Working on this Week?"* thread to drive first real human traffic.
3. Publish the npm (`wrappers/npm/`) and PyPI (`wrappers/pypi/`) thin wrappers once you have npm/PyPI tokens configured.
4. Pin a subset of the Ruby/PHP audited PRs in `benchmarks/manifest.json` (and add 4 Ruby/PHP adversarial patches to `benchmarks/adversarial/`).
5. Long-term (`v1.0` per [`ROADMAP.md`](../ROADMAP.md)): org-wide shared `testwash.toml` inheritance, semantic self-tamper hardening (low-noise config-weakening diffs), process-verification positioning (*deterministic agent-diff gate*), optional opt-in agentic manifest / MCP checks, versioned JSON/SARIF schemas, cross-file alias tracking, and optional `testwash verify`.
