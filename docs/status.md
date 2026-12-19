# Status

**Works today**

- [x] GitHub link parsing and validation
- [x] Blueprint TOML parsing and validation
- [x] Plan preview with a `Continue? [y/N]` prompt
- [x] `clone` step execution (changes into the cloned repository)
- [x] Automatic requirement verification before steps run (checks and installs missing or outdated tools)
- [x] `install` step (installs every tool in `requirements`)
- [x] `copy_file` step execution
- [x] Default blueprint generated in memory when none is found
- [x] Supabase blueprint lookup (falls back to default for untrustworthy blueprints)
- [x] In-repo blueprint lookup (`better-clone.toml` on `main`, prioritized over the registry)

**Not built yet**

- [ ] Project type detection to suggest richer blueprints
- [ ] Running `docker_build` and `run` steps
- [ ] Blueprint hash and signature checks
