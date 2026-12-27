# testwash Project Status & Handoff Log

Last updated: **2026-12-26**

This file is the single source of truth for any new conversation, collaborator, or fresh agent session picking up `Echolonius/testwash`. See [`docs/OPERATIONS.md`](OPERATIONS.md) for the maintenance playbook and release checklist.

## Snapshot

- **Latest tag:** `v0.16.3` (adds `--hook-target` for 5 AI agents, `--mcp` stdio mode, `server.json`, cross-file skip alias tracking `#11`, `deep/mocked-subject` `#12`, opt-in `agent/*` checks `#14`, opt-in `--verify` isolated runner `#15`, `cargo-binstall`, live GitHub Pages, and `Echolonius/homebrew-tap`)
- **Languages (8 + CI YAML):** Rust, Python, TypeScript/JavaScript, Go, Java, C#/.NET, Ruby, PHP, `.github/workflows/*.yml`
- **Rules:** 48 toggleable rules across `fast` / `standard` / `strict` profiles (+ opt-in `agent/*`, `deep/early-exit-bypass`, `deep/prod-test-env-branch`)
- **Local tests:** 108/108 passing, `clippy -D warnings` clean, `fmt` clean
- **GitHub repo settings:** Discussions enabled (`has_discussions: true`), high-intent AI-agent & CI discovery topics set
- **GitHub traction (as of 2026-12-26):** 0 external stars (1 total including owner), 0 forks, 0 watchers, 0 recorded 14-day views/clones (traffic API lags ~24h)

## Distribution Readiness

- **crates.io:** live (`cargo install testwash`)
- **GitHub Releases:** 4 targets (`linux-x86_64`, `linux-aarch64`, `macos-arm64`, `windows-x86_64`) + `SHA256SUMS.txt` + Sigstore build provenance attestations
- **Install scripts:** `scripts/install.sh`, `scripts/install.ps1`
- **Docker / OCI:** [`Dockerfile`](../Dockerfile) + `.dockerignore` (minimal distroless, non-root)
- **Homebrew:** [`Formula/testwash.rb`](../Formula/testwash.rb) (synced to `v0.16.3` checksums)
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
| `v0.16.0` | `rubocop/rubocop` (10), `sebastianbergmann/phpunit` (4), `laravel/framework` (6) | 19/20 clean; `laravel/framework#63076` genuinely caught (`$this->markTestSkipped`) | **0 false positives**; all 20 pinned at the time (80 total in `v0.16.0`) |

**Adversarial suite (`benchmarks/manifest.json`):** 24/24 checked-in patches caught (**90 total manifest entries**: 24 adversarial + 66 real merged OSS PRs across Rust, Python, TS/JS, Go, Java, C#, Ruby, PHP, Dart, CI, runner configs, and policy).

## Curated Directory Eligibility Notes

- **`github/awesome-copilot`:** PR opened — [`github/awesome-copilot#7544`](https://github.com/github/awesome-copilot/pull/7544) (`hooks/testwash-test-integrity`).
- **`hesreallyhim/awesome-claude-code`** (checked 2026-12-26): requires **>= 14 days old** (eligible **2027-01-09**) or **>= 100 stars**, submitted via the web UI issue form. **Do not submit before 2027-01-09.**
- **`punkpeye/awesome-mcp-servers`** (checked 2026-12-26): requires a backlink to a `glama.ai/mcp/servers` listing.
- **`analysis-tools-dev/static-analysis`** (checked 2026-12-26): requires **6 months public age**, **>= 20 GitHub stars**, and **> 1 human contributor** (bots excluded). **Do not submit yet** — their CI bot auto-closes ineligible PRs.

## Prioritized Next Steps

1. Confirm `Release | v0.16.1` ([run 52005681773](https://github.com/Echolonius/testwash/actions/runs/52005681773)) — **done (7/7 jobs green)**; `Formula/testwash.rb` synced to `v0.16.1` checksums.
2. Ship native AI-agent hook targets (`--hook-target claude-code|codex|cursor|copilot|aider`), `.claude-plugin/marketplace.json`, `.codex/hooks.json`, `AGENTS.md`, and `cargo-binstall` metadata — **done (`bc9888f`)**.
3. Implement diff-only cross-file alias tracking in TS/JS and Python (`#11`).
4. Build opt-in `testwash verify` isolated runner (`#15`) emitting SHA-256-linked `--receipt` evidence.
5. Automate GHCR, npm, PyPI, and Homebrew tap publishing in `release.yml`, and expand read-only OSS precision benchmarks.
