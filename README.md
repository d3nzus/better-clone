<h1 align="center">better-clone</h1>

<p align="center">
  <i>git clone but with extra steps</i>
</p>

<p align="center">
Fork of my previous project Fiatlux, better-clone clones your repo as well as performs the dev environment setup for you
</p>

<p align="center">
  <a href="https://github.com/d3nzus/better-clone/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/d3nzus/better-clone/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="https://github.com/d3nzus/better-clone/releases"><img alt="Version" src="https://img.shields.io/github/v/release/d3nzus/better-clone" /></a>
  <a href="https://github.com/d3nzus/better-clone/blob/main/LICENSE"><img alt="License" src="https://img.shields.io/github/license/d3nzus/better-clone" /></a>
  <a href="https://github.com/d3nzus/better-clone/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/d3nzus/better-clone" /></a>
</p>

> **Early prototype.** The clone workflow works end to end. Dependency installs and file copying are not built yet. See [Status](docs/status.md).

Setting up a project you just cloned usually means copying commands from a README or running a setup script you have not read. 
`better-clone` adds a layer of automation by performing those steps for you. It reads off pre-defined steps from a .toml blueprint file unique to your repo.

## Status

See [`docs/status.md`](docs/status.md).

## Requirements

- Rust and Cargo
- `git` available on your `PATH`

## Installation

Linux (x86_64):

```bash
curl -fsSL https://d3nzus.github.io/better-clone/install.sh | bash
```

Windows (PowerShell):

```bash
irm https://d3nzus.github.io/better-clone/install.ps1 | iex
```

Or download `better-clone-windows-x86_64.exe` manually from
[Releases](https://github.com/d3nzus/better-clone/releases).

## Usage

```bash
better-clone <github-link>
better-clone --help
better-clone --version
better-clone update
```

Accepted link formats:

| Format | Example |
| --- | --- |
| HTTPS | `https://github.com/owner/repo` |
| HTTPS with `.git` | `https://github.com/owner/repo.git` |
| SCP-style SSH | `git@github.com:owner/repo.git` |
| SSH URL | `ssh://git@github.com/owner/repo.git` |

## Blueprint format

A blueprint is a TOML file that describes a repository and the steps to set it up. For a full example, see [`tests/sample_blueprint.toml`](tests/sample_blueprint.toml).

```toml
schema = 1
repo = "github.com/example/web-app"
commit = "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2"

[meta]
description = "Sample"

[[steps]]
type = "clone"

[[steps]]
type = "install"
manager = "npm"

[[steps]]
type = "copy_file"
from = ".env.example"
to = ".env"
overwrite = false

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
| `schema` | yes | Blueprint format version |
| `repo` | yes | Repository the blueprint is for |
| `commit` | no | Commit to pin the blueprint to |
| `meta` | no | Extra information, such as `description` |
| `steps` | yes | Ordered list of steps |

### Step types

| Type | Fields | Runs today? |
| --- | --- | --- |
| `clone` | Uses the top-level `repo` and optional `commit` | Yes |
| `install` | `manager` | Not yet |
| `copy_file` | `from`, `to`, optional `overwrite` | Not yet |
| `docker_build` | `tag`, optional `optional` | Not yet |
| `run` | `command`, optional `optional` | Not yet |

When no blueprint is stored for a repository, `better-clone` builds a minimal one in memory with a single `clone` step and passes it through the same parser as any other blueprint.

## How it works

```text
link ──► validate ──► find blueprint ──► parse ──► preview ──► approve ──► run
```

1. `cli.rs` reads the command-line arguments.
2. `repo_ref.rs` validates and normalizes the GitHub link.
3. `source/` looks for a blueprint in the repo, then Supabase, or builds a default one.
4. `blueprint.rs` parses the TOML into a `Plan`.
5. `plan.rs` creates the human-readable preview.
6. `ui.rs` asks for approval.
7. `executor.rs` runs the approved steps in order.

## Project layout

```text
src/
├── main.rs              # CLI entry point and workflow
├── lib.rs
├── cli.rs               # Argument definitions
├── repo_ref.rs          # GitHub link parsing and validation
├── blueprint.rs         # Blueprint and Step types (serde)
├── source/
│   ├── mod.rs           # Blueprint lookup flow
│   ├── blueprint_helper.rs  # Default blueprint generation
│   ├── in_repo.rs       # In-repo source (stub)
│   └── supabase.rs      # Supabase blueprint lookup
├── plan.rs              # Plan and preview text
├── ui.rs                # Approval prompt and terminal helpers
├── executor.rs          # Step execution
├── detect.rs            # Planned: suggest steps for repos
├── trust.rs             # Planned: hash and signature checks
└── error.rs             # Planned: shared error types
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

## Roadmap

Details are in [`docs/build_order.md`](docs/build_order.md).

| Version | Goal |
| --- | --- |
| v0.1 | Parse the link, show a preview, run `git clone` |
| v0.2 | `Blueprint` and `Step` types, `install` and `copy_file`, executor, local blueprint file |
| v0.3 | In-repo `.better-clone.toml` |
| v0.4 | Supabase registry fetch with hash checks |
| v0.5 | Detect steps for repos with no blueprint (Node and Python first) |
| Later | Signatures, Docker steps, sandboxing, more detectors |

### Example session

```text
$ better-clone https://github.com/example/web-app
Searching for blueprint for example/web-app..
No blueprint found. Loading default(clone only)
Blueprint loaded.

better-clone will:
    1. clone github.com/example/web-app


            Nothing else will run.
            
Continue? [y/N] y
...
Clone completed successfully.
```

Answer anything other than `y` and it prints `cancelled clone.` and exits without running any step.
