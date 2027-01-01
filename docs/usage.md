# Usage

```bash
postclone <repo-link> [options]
postclone --config <variable> [value]
postclone --help
postclone --version
postclone --update
```

## Clone options

Clone options can be placed before or after the link:

| Option | Meaning |
| --- | --- |
| `--full`, `--no-blobless` | Clone full blob history instead of the default blobless clone (`--filter=blob:none`) |
| `--depth <n>` | Create a shallow clone with depth `n` |
| `-b <name>`, `--branch <name>` | Clone and check out `<name>` instead of the default branch |

Clones are blobless by default to keep downloads lighter; blobs from older history are fetched on demand by git. Combine `--full` with `--depth` or `--branch` if you want a full-history clone restricted to a single branch or depth. When `--branch` is supplied, `postclone` checks that the branch exists on the remote repository before loading the blueprint.

## Accepted link formats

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

## Configuration

Config values are stored in `config.toml` under the platform config directory (`~/.config/postclone/config.toml` on Linux, `~/Library/Application Support/postclone/config.toml` on macOS, `%APPDATA%\postclone\config.toml` on Windows). Existing settings under the legacy `better-clone` directory are read as a fallback when the new config file does not exist yet.

| Variable | Values | Default | Meaning |
| --- | --- | --- | --- |
| `platform` | OS name | detected OS | Read-only. Recorded on first use and used by install/verify steps |
| `trust` | `true` / `false` | `false` | Accept unverified exact-author blueprints from the registry |
| `infer` | `true` / `false` | `false` | Experimental inference mode; detects project files and infers blueprint requirements from the `tool_files` table, falling back to the default blueprint when inference fails |
| `github_token` | GitHub PAT | not set | Token for private in-repo blueprint lookups, inference, and HTTPS clones |

View a variable with `postclone --config <variable>`. Set a writable boolean with `postclone --config <variable> <true|false>`.

## Private repositories

HTTPS clones and private blueprint lookups use `github_token`. Set one with:

```bash
postclone --config github_token <token>
```

Use a fine-grained PAT with access to the repository and `Contents: Read` permission, or a classic PAT with the `repo` scope. `postclone --config github_token` shows whether a token is configured without printing it, and `postclone --config github_token clear` removes it. On Unix, `config.toml` is written with `0600` permissions.

SSH links are cloned over SSH using your existing SSH agent/key setup; the token is not sent to git for SSH clones. Note that the in-repo blueprint is fetched over HTTPS, so reading `postclone.toml` from a private repository still requires `github_token` even when cloning with SSH.
