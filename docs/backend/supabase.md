# Supabase backend

Blueprints are stored in the `blueprints` table and queried through the Supabase REST API.

- Endpoint: `https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints`
- Auth: `SUPABASE_PUBLIC_KEY`, sent as both `apikey` and `Authorization: Bearer`. Resolution order: runtime env/`.env` override, compile-time env override, then the built-in publishable key default.
- The key is a Supabase publishable (`sb_publishable_...`) key and is public by design. Access control must be enforced with Row Level Security (RLS): anon access should be read-only for `blueprints` and `app_config`. Never embed a secret/service-role key.
- Match: `author = repo_ref.owner` and `repo-name = repo_ref.name`, ordered by `trustworthy` descending.
- Fallback match: if no author/repo row exists, lookup matches `repo-name = repo_ref.name` and `trustworthy = true`, ordered by `author` ascending. This supports forks published under a different author, while never selecting an untrustworthy row from another author.
- Fields used: `blueprint-string`, `trustworthy`.

If an exact-author row has `trustworthy = false`, lookup returns `Untrustworthy` unless trust mode is enabled, so the caller falls back to the default blueprint without uploading it (preventing duplicate rows). Untrustworthy rows from another author are never used as a fallback and do not suppress uploading a default blueprint for the requested author. The caller pins the parsed plan's `repo` field to the user-supplied repository link before execution, so a fork blueprint does not clone the upstream repository.

When the default blueprint is used because no row matched, and setup completes successfully, the generated blueprint is uploaded to `blueprints` with `author`, `repo-name`, `blueprint-string`, and `trustworthy = false`.

Other tables queried by the same REST client:

- `app_config` — `key = 'latest_version'` returns `value`, used by update checks.
- `version_syntax` — `tool` returns `syntax`, used by dependency verification.
- `install_syntax` — `tool` and `platform` return `syntax`, used by dependency installation.
