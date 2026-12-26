# testwash Benchmarks

Reproducible, SHA-256-pinned benchmark suite for `testwash`:

- **`adversarial/` (checked in):** 10 realistic small patches representing AI-agent test weakening across Rust, Python, TypeScript, Go, CI YAML, and `testwash.toml`.
- **Real-world OSS PRs (external, pinned by SHA-256 in `manifest.json`):** 27 unique merged pull requests from `clap-rs/clap`, `pytest-dev/pytest`, `vitest-dev/vitest`, `cli/cli`, and `gin-gonic/gin`.

## Run

Build the release binary and run `run.py` (uses Python 3 standard library only — zero extra dependencies):

```bash
cargo build --release --locked
python3 benchmarks/run.py
```

To include external real-world `.patch` files stored in a local directory:

```bash
python3 benchmarks/run.py --external-dir /path/to/patches
```

Add `--json` for machine-readable output or `--fail-on warning` to evaluate strict warning blocking.
