# Supabase backend

Blueprints are stored in the `blueprints` table and queried through the Supabase REST API.

- Endpoint: `https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints`
- Auth: `SUPABASE_PUBLIC_KEY`, sent as both `apikey` and `Authorization: Bearer`. Resolution order: runtime env/`.env` override, compile-time env override, then the built-in publishable key default.
- The key is a Supabase publishable (`sb_publishable_...`) key and is public by design. Access control must be enforced with Row Level Security (RLS): anon access should be read-only for `blueprints` and `app_config`. Never embed a secret/service-role key.
- Match: `author = repo_ref.owner` and `repo-name = repo_ref.name`.
- Fields used: `blueprint-string`, `trustworthy`.

If no row matches, lookup returns `NotFound`. If the matched row has `trustworthy = false`, lookup returns `Untrustworthy`, so the caller falls back to the default blueprint without uploading it (preventing duplicate rows).

When the default blueprint is used because no row matched, and setup completes successfully, the generated blueprint is uploaded to `blueprints` with `author`, `repo-name`, `blueprint-string`, and `trustworthy = false`.

Other tables queried by the same REST client:

- `app_config` — `key = 'latest_version'` returns `value`, used by update checks.
- `version_syntax` — `tool` returns `syntax`, used by dependency verification.
- `install_syntax` — `tool` and `platform` return `syntax`, used by dependency installation.
