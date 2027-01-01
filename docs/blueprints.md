# Blueprint format

If you want your repository to be usable by `postclone`, add a `postclone.toml` file to the root of your repository's `main` branch. The legacy `better-clone.toml` filename is also read as a fallback when `postclone.toml` is absent.

`postclone` checks for it automatically before looking in the registry, so an in-repo blueprint always takes priority. If the file exists, `postclone` loads it directly instead of using the registry or the default blueprint; an invalid in-repo blueprint causes the run to fail with a parse error rather than falling back.

## Overview

A blueprint is a TOML file that describes a repository and the steps to set it up. For a full example, see [`tests/sample_blueprint.toml`](../tests/sample_blueprint.toml).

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
| `clone` | None; uses the top-level `repo` (clone filter/depth/branch are selected with CLI flags) | Yes |
| `install` | None; installs every tool in `requirements` | Yes |
| `copy_file` | `from`, `to` | Yes |
| `docker_build` | `tag`, optional `optional` | Not yet |
| `run` | `command`, optional `optional` | Not yet |

## Fallback and registry behavior

When no blueprint is found in the repository or registry, `postclone` generates one in memory and passes it through the same parser as any other blueprint. When `infer` mode is enabled, it first lists the repository files and matches them against the Supabase `tool_files` table, adding matching tools to `requirements` and a `[meta]` note warning that the blueprint was inferred and may not be accurate. If inference is disabled or fails, it falls back to a minimal clone-only blueprint with a single `clone` step. If setup using a generated blueprint completes successfully, the blueprint is uploaded to the Supabase registry with `trustworthy = false`, unless Supabase already returned an untrustworthy row for the requested author (which prevents repeat uploads).

Registry lookup matches the requested `author` and `repo-name` first. If no exact row exists, it falls back to a `trustworthy = true` row with the same `repo-name` from another author to support forks. The plan's `repo` is always pinned to the repository link you passed, so a fork blueprint still clones your fork.

For parser implementation details, see [`docs/backend/blueprint_parser.md`](backend/blueprint_parser.md).
