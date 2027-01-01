# Supabase backend

Blueprints are stored in the `blueprints` table and queried through the Supabase REST API.

- Endpoint: `https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints`
- Auth: `SUPABASE_PUBLIC_KEY`, sent as both `apikey` and `Authorization: Bearer`. Resolution order: runtime env/`.env` override, compile-time env override, then the built-in publishable key default.
- The key is a Supabase publishable (`sb_publishable_...`) key and is public by design. Never embed a secret/service-role key. Access control must be enforced with Row Level Security (RLS): anon access needs `SELECT` on `blueprints`, `app_config`, `version_syntax`, `install_syntax`, and `tool_files`, plus `INSERT` on `blueprints` for generated default blueprints. Inserts should be constrained to `trustworthy = false` (and must not allow updates/deletes). If anon inserts are disabled, uploads fail with a warning but clone/setup still succeeds.
- Match: `author = repo_ref.owner` for GitHub repositories and `author = "<host>/<owner>"` for all other providers, with `repo-name = repo_ref.name`, ordered by `trustworthy` descending.
- Fallback match: if no author/repo row exists, lookup matches `repo-name = repo_ref.name` and `trustworthy = true` within the same host (GitHub rows remain legacy unprefixed authors; other providers match `author` with a `<host>/*` prefix), ordered by `author` ascending. This supports forks published under a different author on the same host, while never selecting an untrustworthy row or a row from another provider.
- Fields used: `blueprint-string`, `trustworthy`.

If an exact-author row has `trustworthy = false`, lookup returns `Untrustworthy` unless trust mode is enabled (in which case it is returned as `Found`), so the caller falls back to the default blueprint without uploading it (preventing repeat uploads). Untrustworthy rows from another author are never used as a fallback and do not suppress uploading a default blueprint for the requested author. The caller pins the parsed plan's `repo` field to the user-supplied repository link before execution, so a fork blueprint does not clone the upstream repository.

When the default blueprint is used because no usable row matched, and setup completes successfully, the generated blueprint is uploaded to `blueprints` with `author`, `repo-name`, `blueprint-string`, and `trustworthy = false`. Upload is a plain `POST`: sequential runs are prevented from repeating it by the lookup check, but concurrent first-time clones can insert duplicate rows because the table has no unique constraint on `(author, repo-name)` yet.

Other tables queried by the same REST client:

- `app_config` — `key = 'latest_version'` returns `value`, used by update checks.
- `version_syntax` — `tool` returns `syntax`, used by dependency verification.
- `install_syntax` — `tool` and `platform` return `syntax`, used by dependency installation.
- `tool_files` — `tool_name` (repository file name, e.g. `Cargo.toml`) and `tool_file` (tool command name, e.g. `cargo`); all rows are fetched during blueprint inference and matched against repository files by full path or basename.
