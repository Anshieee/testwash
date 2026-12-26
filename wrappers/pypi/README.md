# testwash (PyPI wrapper)

Thin stdlib-only Python wrapper that downloads the checksum-verified [`testwash`](https://github.com/Echolonius/testwash) release binary, caches it under `~/.cache/testwash/`, and forwards all arguments and exit codes.

```bash
uvx testwash --demo
# or
pipx run testwash --demo
```

Requires Python 3.9+. Verify provenance directly with `gh attestation verify`.
