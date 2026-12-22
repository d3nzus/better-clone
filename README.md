<h1 align="center">better-clone</h1>

<p align="center">
  <i>git clone but with extra steps</i>
</p>

<p align="center">
  <a href="https://github.com/d3nzus/better-clone/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/d3nzus/better-clone/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="https://github.com/d3nzus/better-clone/releases"><img alt="Version" src="https://img.shields.io/github/v/release/d3nzus/better-clone" /></a>
  <a href="https://github.com/d3nzus/better-clone/blob/main/LICENSE"><img alt="License" src="https://img.shields.io/github/license/d3nzus/better-clone" /></a>
  <a href="https://github.com/d3nzus/better-clone/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/d3nzus/better-clone" /></a>
  <a href="https://github.com/d3nzus/better-clone/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/d3nzus/better-clone/total" /></a>
</p>

Setting up a project you just cloned usually means copying commands from a README or running a setup script you have not read. 
`better-clone` adds a layer of automation by performing those steps for you. It reads off pre-defined steps from a .toml blueprint file unique to your repo.

<p align="center">
  <img src="docs/demo.gif" alt="better-clone demo" width="600" />
</p>




> **Early prototype.** The clone workflow works end to end. Docker build and custom run steps are not built yet. See [Status](docs/status.md).

## Tech Stack

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-000000?style=flat-square&logo=rust&logoColor=white" />
  <img alt="Cargo" src="https://img.shields.io/badge/Cargo-1.85+-000000?style=flat-square&logo=rust&logoColor=white" />
  <img alt="TOML" src="https://img.shields.io/badge/TOML-blueprints-9C4121?style=flat-square&logo=toml&logoColor=white" />
  <img alt="Supabase" src="https://img.shields.io/badge/Supabase-registry-3FCF8E?style=flat-square&logo=supabase&logoColor=white" />
</p>

<p align="center">
  <img alt="serde" src="https://img.shields.io/badge/serde-serialization-DEA584?style=flat-square" />
  <img alt="ureq" src="https://img.shields.io/badge/ureq-HTTP_client-4A90D9?style=flat-square" />
  <img alt="indicatif" src="https://img.shields.io/badge/indicatif-cli_progress-E8A33D?style=flat-square" />
  <img alt="pico-args" src="https://img.shields.io/badge/pico--args-argument_parsing-8B949E?style=flat-square" />
</p>

## Installation

Linux (x86_64):

```bash
curl -fsSL https://d3nzus.github.io/better-clone/install.sh | bash
```

Windows (PowerShell):

```powershell
irm https://d3nzus.github.io/better-clone/install.ps1 | iex
```

## Usage

```bash
better-clone <github-link>
better-clone --help
better-clone --version
better-clone --update
```

Accepted link formats:

| Format | Example |
| --- | --- |
| HTTPS | `https://github.com/owner/repo` |
| HTTPS with `.git` | `https://github.com/owner/repo.git` |
| SCP-style SSH | `git@github.com:owner/repo.git` |
| SSH URL | `ssh://git@github.com/owner/repo.git` |

## Use your repo with better-clone

If you want your repository to be usable by `better-clone`, add a `better-clone.toml` file to the root of your repository's `main` branch.

`better-clone` checks for it automatically before looking in the registry, so an in-repo blueprint always takes priority. If the file exists and parses successfully, `better-clone` loads it directly from your repository instead of using the registry or the default blueprint.

## Blueprint format

A blueprint is a TOML file that describes a repository and the steps to set it up. For a full example, see [`tests/sample_blueprint.toml`](tests/sample_blueprint.toml).

```toml
schema = 1
repo = "github.com/example/web-app"
commit = "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2"

requirements = [
    { tool = "node", min_version = "22" },
]

[meta]
description = "Sample"
before_msg = "This will clone the sample web app and prepare local configuration."
after_msg = "Setup complete. Follow the project README to start developing."

[[steps]]
type = "clone"

[[steps]]
type = "install"

[[steps]]
type = "copy_file"
from = ".env.example"
to = ".env"

[[steps]]
type = "docker_build"
tag = "web-app:dev"
optional = true

[[steps]]
type = "run"
command = "echo hello"
```

### Top-level fields:

| Field | Required | Meaning |
| --- | --- | --- |
| `schema` | no | Blueprint format version |
| `repo` | yes | Repository the blueprint is for |
| `commit` | no | Commit the blueprint is pinned to (not yet checked out by the executor) |
| `requirements` | no | Tools required by the project (`tool`, optional `min_version`); when non-empty, a `verify` step is added at the start of the plan to verify and install them |
| `meta` | no | Extra information: optional `description` and `before_msg` shown in the preview, and optional `after_msg` shown after cloning |
| `steps` | yes | Ordered list of steps |

### Step types

| Type | Fields | Runs today? |
| --- | --- | --- |
| `clone` | None; uses the top-level `repo` | Yes |
| `install` | None; installs every tool in `requirements` | Yes |
| `copy_file` | `from`, `to` | Yes |
| `docker_build` | `tag`, optional `optional` | Not yet |
| `run` | `command`, optional `optional` | Not yet |

When no blueprint is found in the repository or registry, `better-clone` reports that no blueprint was found, falls back to a minimal default blueprint built in memory with a single `clone` step, and passes it through the same parser as any other blueprint.

## How it works

```text
link ──► validate ──► find blueprint ──► parse ──► preview ──► approve ──► run
```

1. `frontend/cli.rs` reads the command-line arguments.
2. `core/repo_ref.rs` validates and normalizes the GitHub link.
3. `source/` looks for a blueprint in the repo, then database, or builds a default one.
4. `core/blueprint.rs` parses the TOML into a `Plan`.
5. `core/plan.rs` creates the human-readable preview.
6. `frontend/ui.rs` asks for approval.
7. `executor/` runs the approved steps in order.

## Project layout

```text
src/
├── main.rs              # CLI entry point and dispatch
├── lib.rs
├── frontend/
│   ├── mod.rs
│   ├── cli.rs           # Argument definitions
│   └── ui.rs            # Approval prompt and terminal helpers
├── core/
│   ├── mod.rs
│   ├── repo_ref.rs      # GitHub link parsing and validation
│   ├── blueprint.rs     # Blueprint and Step types (serde)
│   └── plan.rs          # Plan and preview text
├── source/
│   ├── mod.rs           # Blueprint lookup flow
│   ├── create_blueprint.rs   # Default blueprint generation
│   ├── in_repo.rs       # In-repo blueprint lookup
|   ├── infer_blueprint.rs   # Blueprint inference (planned; currently a stub)
│   └── supabase.rs      # Database blueprint lookup and syntax tables
├── executor/
│   ├── mod.rs           # Step execution loop
│   ├── clone.rs         # git clone step
│   ├── copy_file.rs     # copy_file step
│   ├── install.rs       # Dependency installation
│   ├── verify.rs        # Dependency version checks
│   └── command.rs       # Command template rendering
├── app/
│   ├── mod.rs
│   ├── run.rs           # Clone workflow orchestration
│   ├── config.rs        # Platform detection and config storage
│   └── update.rs        # Self-update handling
├── trust.rs             # Planned: hash and signature checks (stub)
└── error.rs             # Planned: shared error types (stub)
tests/
```

## Development

Run the same checks as CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

The workflow in `.github/workflows/ci.yml` runs these on every push and pull request.
