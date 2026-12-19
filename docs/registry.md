# Blueprint registry

Repositories that currently have a blueprint stored in the Supabase `blueprints` registry.

| Repository | Description | Requirements | Trustworthy |
| --- | --- | --- | --- |
| [sleeping-angels/migo](https://github.com/sleeping-angels/migo) | Miagao Incident Gateway for Operations | `node` >= 22, `pnpm` >= 10, `docker` | Yes |
| [d3nzus/better-clone](https://github.com/d3nzus/better-clone) | Sample | `cargo` >= 1.100, `git` | Yes |
| [vitejs/vite](https://github.com/vitejs/vite) | ViteJS | `pnpm` | No |
| [expressjs/express](https://github.com/expressjs/express) | ExpressJS | `node` >= 18 | No |

Only blueprints marked **Trustworthy** can be retrieved from the registry. Untrustworthy blueprints are rejected during lookup, so those repositories fall back to their in-repo `better-clone.toml` (if present) or the default blueprint.
