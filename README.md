

<h1 align="center">postclone</h1>

<p align="center">
  <i>git clone but with extra steps</i>
</p>

<p align="center">
  <a href="https://github.com/d3nzus/postclone/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/d3nzus/postclone/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="https://github.com/d3nzus/postclone/releases"><img alt="Version" src="https://img.shields.io/github/v/release/d3nzus/postclone" /></a>
  <a href="https://github.com/d3nzus/postclone/blob/main/LICENSE"><img alt="License" src="https://img.shields.io/github/license/d3nzus/postclone" /></a>
  <a href="https://github.com/d3nzus/postclone/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/d3nzus/postclone" /></a>
  <a href="https://github.com/d3nzus/postclone/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/d3nzus/postclone/total" /></a>
</p>

Setting up a project you just cloned usually means copying commands from a README or running a setup script you have not read. 
`postclone` adds a layer of automation by performing those steps for you. It reads off pre-defined steps from a .toml blueprint file unique to your repo.

<p align="center">
  <img src="docs/demo.gif" alt="postclone demo" width="600" />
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
curl -fsSL https://d3nzus.github.io/postclone/install.sh | bash
```

Windows (PowerShell):

```powershell
irm https://d3nzus.github.io/postclone/install.ps1 | iex
```

## Usage

```bash
postclone <repo-link> [options]
postclone --config <variable> [value]
postclone --help
postclone --version
postclone --update
```

Clone options (can be placed before or after the link):

| Option | Meaning |
| --- | --- |
| `--full`, `--no-blobless` | Clone full blob history instead of the default blobless clone (`--filter=blob:none`) |
| `--depth <n>` | Create a shallow clone with depth `n` |
| `-b <name>`, `--branch <name>` | Clone and check out `<name>` instead of the default branch |

Clones are blobless by default to keep downloads lighter; blobs from older history are fetched on demand by git. Combine `--full` with `--depth` or `--branch` if you want a full-history clone restricted to a single branch or depth. When `--branch` is supplied, `postclone` checks that the branch exists on the remote repository before loading the blueprint.

Accepted link formats:

| Format | Example |
| --- | --- |
| HTTPS | `https://github.com/owner/repo` |
| HTTPS with `.git` | `https://github.com/owner/repo.git` |
| SCP-style SSH | `git@github.com:owner/repo.git` |
| SSH URL | `ssh://git@github.com/owner/repo.git` |

Supported providers include GitHub, GitLab (including nested groups and self-hosted instances), Bitbucket, Codeberg, SourceHut, Azure DevOps, and self-hosted Gitea/Forgejo servers:

| Provider | Example |
| --- | --- |
| GitLab | `https://gitlab.com/group/subgroup/project` |
| Bitbucket | `https://bitbucket.org/workspace/repo` |
| Codeberg | `https://codeberg.org/owner/repo` |
| SourceHut | `https://git.sr.ht/~user/repo` |
| Azure DevOps | `https://dev.azure.com/org/project/_git/repo` |
| Self-hosted | `https://git.example.com/owner/repo` |

### Configuration

Config values are stored in `config.toml` under the platform config directory (`~/.config/postclone/config.toml` on Linux, `~/Library/Application Support/postclone/config.toml` on macOS, `%APPDATA%\postclone\config.toml` on Windows). Existing settings under the legacy `better-clone` directory are read as a fallback when the new config file does not exist yet.

| Variable | Values | Default | Meaning |
| --- | --- | --- | --- |
| `platform` | OS name | detected OS | Read-only. Recorded on first use and used by install/verify steps |
| `trust` | `true` / `false` | `false` | Accept unverified exact-author blueprints from the registry |
| `infer` | `true` / `false` | `false` | Experimental inference mode; detects project files and infers blueprint requirements from the `tool_files` table, falling back to the default blueprint when inference fails |
| `github_token` | GitHub PAT | not set | Token for private in-repo blueprint lookups, inference, and HTTPS clones |

View a variable with `postclone --config <variable>`. Set a writable boolean with `postclone --config <variable> <true|false>`.

### Private repositories

HTTPS clones and private blueprint lookups use `github_token`. Set one with:

```bash
postclone --config github_token <token>
```

Use a fine-grained PAT with access to the repository and `Contents: Read` permission, or a classic PAT with the `repo` scope. `postclone --config github_token` shows whether a token is configured without printing it, and `postclone --config github_token clear` removes it. On Unix, `config.toml` is written with `0600` permissions.

SSH links are cloned over SSH using your existing SSH agent/key setup; the token is not sent to git for SSH clones. Note that the in-repo blueprint is fetched over HTTPS, so reading `postclone.toml` from a private repository still requires `github_token` even when cloning with SSH.

## Use your repo with postclone

If you want your repository to be usable by `postclone`, add a `postclone.toml` file to the root of your repository's `main` branch.

`postclone` checks for it automatically before looking in the registry, so an in-repo blueprint always takes priority. If the file exists, `postclone` loads it directly instead of using the registry or the default blueprint; an invalid in-repo blueprint causes the run to fail with a parse error rather than falling back.

See [Blueprint format](docs/blueprints.md) for the full file format and step types.

## Documentation

- [Blueprint format](docs/blueprints.md)
- [How it works](docs/architecture.md)
- [Blueprint registry](docs/registry.md)
- [Status](docs/status.md)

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
│   ├── repo_ref.rs      # Repository link parsing and validation
│   ├── blueprint.rs     # Blueprint and Step types (serde)
│   └── plan.rs          # Plan and preview text
├── source/
│   ├── mod.rs           # Blueprint lookup flow
│   ├── create_blueprint.rs   # Default blueprint generation (with inference fallback)
│   ├── in_repo.rs       # In-repo blueprint lookup
│   ├── infer_blueprint.rs   # Blueprint inference from repository files
│   └── supabase.rs      # Database blueprint lookup, upload, and syntax tables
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
│   ├── github.rs        # GitHub token request/git auth helpers
│   └── update.rs        # Self-update handling
├── trust.rs             # Planned: hash and signature checks (stub)
└── error.rs             # Planned: shared error types (empty stub)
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

## Contributing

Contributions of all kinds are welcome, including bug fixes, new blueprint steps, and documentation improvements. See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow, commit conventions, and how to open a pull request.

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md). Please be respectful and constructive, and help keep `postclone` a welcoming environment for everyone.
