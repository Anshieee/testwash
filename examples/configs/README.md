# Starter `testwash.toml` Configs

Pick the starter closest to your repository and copy it to `./testwash.toml`:

| Project type | File | Default stance |
| --- | --- | --- |
| OSS library or CLI | [`library.toml`](library.toml) | Balanced `standard` profile, fails on warnings |
| Generated SDK / OpenAPI repo | [`sdk-codegen.toml`](sdk-codegen.toml) | Fails on errors, ignores generated stub dirs you list |
| TypeScript / JS web monorepo | [`monorepo-web.toml`](monorepo-web.toml) | Fails on errors; platform guards (`it.runIf`) warn without blocking |
| AI eval / benchmark harness | [`eval-harness.toml`](eval-harness.toml) | `strict` profile + `deep/early-exit-bypass` + `deep/prod-test-env-branch` + `agent/*` |
| Legacy repo (incremental rollout) | [`legacy-ratchet.toml`](legacy-ratchet.toml) | Fails only on *newly introduced* findings via `--baseline` |
| Robotics / simulation / HPC | [`robotics-hpc.toml`](robotics-hpc.toml) | Flags `GTEST_SKIP()`, `DISABLED_`, GPU skips, and `skip_tests` via `[[custom_rules]]` |

```sh
# Example: adopt the eval-harness preset
cp examples/configs/eval-harness.toml testwash.toml
```

Verify any config locally with `testwash --config testwash.toml --list-rules`.
