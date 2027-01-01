# Architecture

`postclone` takes a repository link, loads a TOML blueprint, shows the steps for approval, then executes them.

## How it works

```text
link ──► validate ──► find blueprint ──► parse ──► preview ──► approve ──► run
```

1. `frontend/cli.rs` reads the command-line arguments.
2. `core/repo_ref.rs` validates and normalizes repository links for GitHub, GitLab, Bitbucket, Codeberg, SourceHut, Azure DevOps, and self-hosted Git hosts.
3. `app/run.rs` checks for updates, validates any requested `--branch` against the remote repository, then calls `source/` to look for a blueprint in the repo, the registry, or build a default one.
4. `core/blueprint.rs` parses the TOML into a `Plan`, and the plan's `repo` is pinned to the requested link.
5. `core/plan.rs` creates the human-readable preview.
6. `frontend/ui.rs` asks for approval.
7. `executor/` runs the approved steps in order, then uploads a generated default blueprint after successful setup.

## Pipeline

| Stage | Module | Responsibility |
| --- | --- | --- |
| CLI | `frontend/cli.rs`, `main.rs` | Parse arguments, dispatch commands, map errors to exit codes |
| Workflow | `app/run.rs` | Coordinate update check, lookup, parsing, preview, execution, and upload |
| Validation | `core/repo_ref.rs` | Parse and validate repository links into a `RepoRef` (`host`, `owner`, `name`, provider) |
| Lookup | `source/` | Resolve a blueprint string for a `RepoRef` |
| Parsing | `core/blueprint.rs` | Deserialize TOML into `Blueprint`, convert to `Plan` |
| Preview | `core/plan.rs` | Render a human-readable preview of a `Plan` |
| Approval | `frontend/ui.rs` | Print preview and ask `Continue? [y/N]` |
| Execution | `executor/` | Run steps in order |

## Blueprint lookup (`src/source/`)

`retrieve_blueprint` checks sources in order:

1. **In-repo** (`in_repo.rs`) — fetches `postclone.toml` from the root of the `main` branch (`https://raw.githubusercontent.com/<owner>/<repo>/main/postclone.toml`); a `404` means not found. When `github_token` is configured, the request carries a Bearer token so private repositories can be read; `401`/`403` returns an authentication error with a config hint. For non-GitHub providers there is no token configuration, so `401`/`403` and HTML login pages are treated as not found so lookup continues to the registry/default blueprint
2. **Supabase** (`supabase.rs`) — fetches a matching row by `author` and `repo-name` from the `blueprints` table, ordered by `trustworthy` descending; if no exact row exists, it falls back to a `trustworthy = true` row with the same `repo-name` from another author to support forks, ordered by `author` ascending. An untrustworthy exact-author row returns `Untrustworthy` unless trust mode is enabled (in which case it is accepted as `Found`)
3. **Inferred / Default** (`create_blueprint.rs`) — when `infer` mode is enabled, `infer_blueprint.rs` lists repository files through the GitHub trees API and cross-checks them against the Supabase `tool_files` table (`tool_name` file names mapped to `tool_file` tools). Matching files become `requirements` in the generated blueprint, which includes a `[meta]` warning that it was inferred and may not be accurate. If inference fails or is disabled, a minimal `clone`-only blueprint is generated instead. Inferred and default results are distinguished by `BlueprintOrigin::Inferred` and `BlueprintOrigin::Default`.

Each source returns `RetrieveResult` (`Found(String)`, `NotFound`, `Untrustworthy`, `Err(String)`). Sources are checked in order and the first `Found` wins immediately. Errors from failing sources are reported together and abort the lookup. If there are no errors and no source returns `Found`, the default blueprint is generated in memory and passed through the same parser. If setup completes using the generated blueprint, it is uploaded to Supabase with `trustworthy = false`, unless Supabase already returned an untrustworthy exact-author row for that repository.

## Data model

- `RepoRef` — validated repository identity; provides `slug()`, `web_url()`, `clone_url()`, `repo_id()`, and `provider()`.
- `Blueprint` — parsed TOML document (`schema`, `repo`, `commit`, `requirements`, `meta`, `steps`).
- `Plan` — executable form (`repo`, `commit`, `requirements`, `steps`); created by `Blueprint::into_plan`.
- `Step` — tagged enum (`clone`, `verify`, `install`, `copy_file`, `docker_build`, `run`). `Blueprint::into_plan` inserts `verify` at the start of the plan when `requirements` is non-empty; blueprints cannot declare `verify` explicitly.

`Blueprint` owns the format; `Plan` is the unit passed to preview and executor. Regardless of blueprint source, `Plan::repo` is pinned to the repository link supplied by the user before preview, so a registry blueprint for a fork always clones the requested fork rather than the blueprint author's repository.

## Execution and safety

Nothing runs before the user approves the preview. Inputs are normalized by `RepoRef` before use, and the executor invokes `git clone` via `Command` arguments rather than a shell.

Today `Step::Clone`, `Step::Verify`, `Step::Install`, and `Step::CopyFile` execute. When `requirements` is non-empty, conversion inserts `Step::Verify` at the start of the plan, so verification happens before `clone` and appears in the preview; requirement tool names are validated as command names to prevent path-based command execution. After `clone`, the executor changes the process working directory into the cloned repository, so `copy_file` paths resolve inside it. `Step::DockerBuild` and `Step::Run` are accepted by the parser and preview but skipped by the executor. After successful setup with a generated default blueprint, the workflow uploads it to Supabase as untrustworthy (unless an untrustworthy exact-author row already exists); upload failures are shown as a warning and do not fail the command.

Clone transport is preserved from the link supplied by the user: HTTPS links clone over HTTPS, `git@github.com:` links clone over SCP-style SSH, and `ssh://git@github.com/` links clone over SSH URLs. For HTTPS clones with `github_token` configured, the token is injected as an HTTP `Authorization` header via git process environment configuration (`GIT_CONFIG_COUNT`/`http.https://github.com/.extraheader`), never in the URL or command arguments, and `GIT_TERMINAL_PROMPT=0` makes invalid credentials fail fast. SSH clones do not receive the token and rely on the user's SSH agent/key setup. Authentication failures include a hint to update `github_token` or check SSH access.

## Configuration

`app/config.rs` stores user settings in `config.toml` under the platform config directory. If the current `postclone` config file does not exist, the legacy `better-clone` config directory is read as a fallback; the next write uses the new location.

- `platform` — detected on first use and read-only; used by install/verify steps.
- `trust` — when true, accepts unverified exact-author blueprints from the registry. Cross-author fallback always requires `trustworthy = true`.
- `infer` — experimental inference switch; when enabled, `postclone` infers blueprint requirements from repository files via the Supabase `tool_files` table and falls back to the default clone-only blueprint if inference fails.
- `github_token` — optional personal access token for private GitHub lookups, inference API requests, and HTTPS clones. Displayed as configured/not set; clearing uses `postclone --config github_token clear`. On Unix the config file is written with `0600` permissions.

## Planned modules

- `trust.rs` — blueprint hash and signature checks.
- `error.rs` — shared error types (currently errors are `String`).

## Exit codes

- `0` — success (including cancelled clone)
- `1` — runtime/parse/source/execution error
- `2` — invalid CLI arguments or invalid repository link
