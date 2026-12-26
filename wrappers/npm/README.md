# testwash (npm wrapper)

Thin zero-dependency Node wrapper that downloads the checksum-verified [`testwash`](https://github.com/Echolonius/testwash) release binary, caches it under `~/.cache/testwash/`, and forwards all arguments and exit codes.

```bash
npx testwash --demo
```

Requires Node 18+. Verify provenance directly with `gh attestation verify`.
