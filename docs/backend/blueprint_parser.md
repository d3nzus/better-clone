# Blueprint Parser

`src/core/blueprint.rs` deserializes a TOML blueprint into a `Blueprint` and converts it into a `Plan`. Parsing is lenient on optional and unknown fields, and strict on known field types and step types.

## Entry points

```rust
pub fn parse(input: &str) -> Result<Plan, String> = Blueprint::parse(input).map(Blueprint::into_plan)
```

- `Blueprint::parse(&str) -> Result<Blueprint, String>` — deserializes TOML, validates requirement tool names, and rejects explicit `verify` steps.
- `Blueprint::into_plan(self) -> Plan` — drops `schema`, keeps `repo`, `commit`, `meta`, `requirements`, `steps`, and inserts a `Step::Verify` at the start of `steps` when `requirements` is non-empty.

## Schema

```toml
schema = 1                      # optional, u32
repo = "github.com/owner/repo"  # required
commit = "abc123..."            # optional
meta = {                          # optional
    description = "...",          # optional
    before_msg = "...",           # optional, shown in preview
    after_msg = "...",            # optional, shown after setup completes
}
requirements = [
    { tool = "node", min_version = "22" },  # min_version optional
]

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
optional = true                 # optional, default false

[[steps]]
type = "run"
command = "echo hello"
optional = false                # optional, default false
```

## Types

- `Blueprint { schema: Option<u32>, repo: String, commit: Option<String>, requirements: Vec<Requirement>, meta: Meta, steps: Vec<Step> }`
- `Requirement { tool: String, min_version: Option<String> }`
- `Meta { description: Option<String>, before_msg: Option<String>, after_msg: Option<String> }` — all optional; defaults to empty.
- `Step` — internally tagged enum via `type`, with `snake_case` names:
  - `clone` — no fields
  - `verify` — no fields; internal plan step only, rejected in blueprint TOML
  - `install` — no fields
  - `copy_file { from, to }`
  - `docker_build { tag, optional = false }`
  - `run { command, optional = false }`

Optional fields use `#[serde(default)]`. Unknown `type` values and malformed known fields fail deserialization; unknown fields are ignored. Map `toml` errors to `invalid blueprint: <err>`.

## Validation status

Current checks are structural plus requirement tool-name validation: required fields, known step types, field types, and `requirements[].tool` must be a plain command name (no path separators, whitespace, or leading `.`/`-`) to prevent path-based command execution. Blueprints cannot declare an explicit `verify` step; when `requirements` is non-empty, conversion inserts `Step::Verify` at the start of the plan so it appears in the preview and runs before the other steps. There is no semantic validation yet for non-empty `steps`, `schema` version support, `repo` matching the requested link, or `commit` format. The parser itself does not require `repo` to match the requested link; the workflow in `src/app/run.rs` pins `Plan::repo` to the user-supplied repository before preview and execution, so a registry blueprint for a fork clones the requested fork.

Tests live in `tests/blueprint.rs`; the canonical sample is `tests/sample_blueprint.toml`.

## Adding a step type

1. Add a variant to `Step` with its fields and serde defaults.
2. Handle it in `Plan::describe_step` (`src/core/plan.rs`) for the preview.
3. Handle it in `executor/mod.rs` (and a new submodule if needed), or leave it as a no-op until implemented.
4. Update tests, `tests/sample_blueprint.toml`, [`docs/blueprints.md`](../blueprints.md), and this doc.
