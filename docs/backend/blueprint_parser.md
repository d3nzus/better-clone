# Blueprint Parser

`src/blueprint.rs` deserializes a TOML blueprint into a `Blueprint` and converts it into a `Plan`. Parsing is lenient on optional fields and strict on the schema shape.

## Entry points

```rust
pub fn parse(input: &str) -> Result<Plan, String> = Blueprint::parse(input).map(Blueprint::into_plan)
```

- `Blueprint::parse(&str) -> Result<Blueprint, String>` — TOML deserialization only.
- `Blueprint::into_plan(self) -> Plan` — drops `schema` and `meta`, keeps `repo`, `commit`, `steps`.

## Schema

```toml
schema = 1                      # optional, u32
repo = "github.com/owner/repo"  # required
commit = "abc123..."            # optional
meta = { description = "..." }  # optional

[[steps]]
type = "clone"

[[steps]]
type = "install"
manager = "npm"

[[steps]]
type = "copy_file"
from = ".env.example"
to = ".env"
overwrite = false               # optional, default false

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

- `Blueprint { schema: Option<u32>, repo: String, commit: Option<String>, meta: Meta, steps: Vec<Step> }`
- `Meta { description: Option<String> }` — defaults to empty.
- `Step` — internally tagged enum via `type`, with `snake_case` names:
  - `clone` — no fields
  - `install { manager }`
  - `copy_file { from, to, overwrite = false }`
  - `docker_build { tag, optional = false }`
  - `run { command, optional = false }`

Optional fields use `#[serde(default)]`. Unknown `type` values and unknown fields fail deserialization. Map `toml` errors to `invalid blueprint: <err>`.

## Validation status

Current checks are structural: required fields, known step types, and field types. There is no semantic validation yet (for example, non-empty `steps`, `schema` version support, `repo` matching the requested link, or `commit` format).

Tests live in `tests/blueprint.rs`; the canonical sample is `tests/sample_blueprint.toml`.

## Adding a step type

1. Add a variant to `Step` with its fields and serde defaults.
2. Handle it in `Plan::describe_step` (`src/plan.rs`) for the preview.
3. Handle it in `executor.rs` (or leave it as a no-op until implemented).
4. Update tests, `tests/sample_blueprint.toml`, README, and this doc.
