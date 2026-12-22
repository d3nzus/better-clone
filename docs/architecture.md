# Architecture

`better-clone` takes a GitHub link, loads a TOML blueprint, shows the steps for approval, then executes them.

## Pipeline

```text
link ──► validate ──► find blueprint ──► parse ──► preview ──► approve ──► execute
```

| Stage | Module | Responsibility |
| --- | --- | --- |
| CLI | `frontend/cli.rs`, `main.rs` | Parse arguments, dispatch commands, map errors to exit codes |
| Workflow | `app/run.rs` | Coordinate update check, lookup, parsing, preview, execution, and upload |
| Validation | `core/repo_ref.rs` | Parse and validate GitHub links into a `RepoRef` (`owner`, `name`) |
| Lookup | `source/` | Resolve a blueprint string for a `RepoRef` |
| Parsing | `core/blueprint.rs` | Deserialize TOML into `Blueprint`, convert to `Plan` |
| Preview | `core/plan.rs` | Render a human-readable preview of a `Plan` |
| Approval | `frontend/ui.rs` | Print preview and ask `Continue? [y/N]` |
| Execution | `executor/` | Run steps in order |

## Blueprint lookup (`src/source/`)

`retrieve_blueprint` checks sources in order:

1. **In-repo** (`in_repo.rs`) — fetches `better-clone.toml` from the root of the `main` branch (`https://raw.githubusercontent.com/<owner>/<repo>/main/better-clone.toml`); a `404` means not found
2. **Supabase** (`supabase.rs`) — fetches a matching row by `author` and `repo-name` from the `blueprints` table; if none exists, it falls back to a `trustworthy = true` row with the same `repo-name` from another author to support forks. An untrustworthy row for the requested author is treated as untrustworthy unless trust mode is enabled, falling back to the default blueprint
3. **Default** (`create_blueprint.rs`) — generates a minimal `clone`-only blueprint

Each source returns `RetrieveResult` (`Found(String)`, `NotFound`, `Untrustworthy`, `Err(String)`). Sources are checked in order and the first `Found` wins immediately. If no source has a blueprint, errors from any failing sources are reported together; if there are no errors, the CLI warns that no blueprint was found, generates the default blueprint in memory, and passes it through the same parser. If setup completes using the generated blueprint, it is uploaded to Supabase with `trustworthy = false`, unless Supabase already returned an untrustworthy row for that repository.

## Data model

- `RepoRef` — validated repository identity; provides `slug()`, `web_url()`, `clone_url()`.
- `Blueprint` — parsed TOML document (`schema`, `repo`, `commit`, `requirements`, `meta`, `steps`).
- `Plan` — executable form (`repo`, `commit`, `requirements`, `steps`); created by `Blueprint::into_plan`.
- `Step` — tagged enum (`clone`, `verify`, `install`, `copy_file`, `docker_build`, `run`). `Blueprint::into_plan` inserts `verify` at the start of the plan when `requirements` is non-empty; blueprints cannot declare `verify` explicitly.

`Blueprint` owns the format; `Plan` is the unit passed to preview and executor. Regardless of blueprint source, `Plan::repo` is pinned to the repository link supplied by the user before preview, so a registry blueprint for a fork always clones the requested fork rather than the blueprint author's repository.

## Execution and safety

Nothing runs before the user approves the preview. Inputs are normalized by `RepoRef` before use, and the executor invokes `git clone` via `Command` arguments rather than a shell.

Today `Step::Clone`, `Step::Verify`, `Step::Install`, and `Step::CopyFile` execute. When `requirements` is non-empty, conversion inserts `Step::Verify` at the start of the plan, so verification happens before `clone` and appears in the preview; requirement tool names are validated as command names to prevent path-based command execution. After `clone`, the executor changes the process working directory into the cloned repository, so `copy_file` paths resolve inside it. `Step::DockerBuild` and `Step::Run` are accepted by the parser and preview but skipped by the executor.

## Planned modules

- `detect.rs` — inspect a cloned repo and suggest steps.
- `trust.rs` — blueprint hash and signature checks.
- `error.rs` — shared error types (currently errors are `String`).

## Exit codes

- `0` — success (including cancelled clone)
- `1` — runtime/parse/source/execution error
- `2` — invalid CLI arguments or invalid GitHub link
