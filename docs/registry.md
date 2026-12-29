# Blueprint registry

Repositories that currently have a blueprint stored in the Supabase `blueprints` registry.

| Repository | Description | Requirements | Trustworthy |
| --- | --- | --- | --- |
| [sleeping-angels/migo](https://github.com/sleeping-angels/migo) | Miagao Incident Gateway for Operations | `node` >= 22, `pnpm` >= 10, `docker` | Yes |
| [d3nzus/better-clone](https://github.com/d3nzus/better-clone) | Sample | `cargo` >= 1.100, `git` | Yes |
| [vitejs/vite](https://github.com/vitejs/vite) | ViteJS | `pnpm` | No |
| [expressjs/express](https://github.com/expressjs/express) | ExpressJS | `node` >= 18 | No |

By default, only blueprints marked **Trustworthy** are retrieved from the registry. An untrustworthy exact-author row is rejected unless trust mode is enabled with `better-clone --config trust true`, in which case it is accepted. Cross-author fallback lookup by repository name always requires `trustworthy = true`. When no usable row is found, `better-clone` generates a blueprint in memory: when `infer` mode is enabled it attempts blueprint inference from repository files first, otherwise or on failure it falls back to the default clone-only blueprint.

After a successful setup using a generated (inferred or clone-only) blueprint, the blueprint is uploaded to the registry as untrustworthy unless an untrustworthy exact-author row already exists for that repository. Concurrent first-time clones can still create duplicate rows because the table has no unique constraint yet.
