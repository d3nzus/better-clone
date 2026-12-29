# Status

**Works today**

- [x] GitHub link parsing and validation
- [x] Blueprint TOML parsing and validation
- [x] Plan preview with a `Continue? [y/N]` prompt
- [x] `clone` step execution (changes into the cloned repository)
- [x] `verify` plan step inserted from requirements (checks and installs missing or outdated tools)
- [x] `install` step (installs every tool in `requirements`)
- [x] `copy_file` step execution
- [x] Default blueprint generated in memory when none is found and uploaded after successful setup (unless an untrustworthy exact-author row exists)
- [x] Supabase blueprint lookup (exact `author` + `repo-name`, plus `trustworthy = true` cross-author fallback by repo name for forks)
- [x] In-repo blueprint lookup (`better-clone.toml` on `main`, prioritized over the registry)
- [x] Configurable trust mode and experimental infer switch (`better-clone --config`)
- [x] Plan repository pinned to the user-supplied link before preview/execution
- [x] Self-update check on run and `--update` self-update command (`app_config.latest_version`)
- [x] `github_token` config for private GitHub blueprint lookups, inference API requests, and HTTPS clones
- [x] SSH clone links preserved as SSH instead of normalized to HTTPS
- [x] Project type detection / blueprint inference from repository files (`infer` mode; uses `tool_files` and warns that inferred blueprints may be inaccurate)

**Not built yet**
- [ ] Running `docker_build` and `run` steps
- [ ] Blueprint hash and signature checks
- [ ] Database-level unique constraint / idempotent upload for concurrent duplicate uploads
