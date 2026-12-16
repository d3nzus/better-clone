# Supabase backend

Blueprints are stored in the `blueprints` table and queried through the Supabase REST API.

- Endpoint: `https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints`
- Auth: `SUPABASE_PUBLIC_KEY` from `.env`, sent as both `apikey` and `Authorization: Bearer`.
- Match: `author = repo_ref.owner` and `repo-name = repo_ref.name`.
- Fields used: `blueprint-string`, `trustworthy`.

If no row matches, lookup returns `NotFound`. If the matched row has `trustworthy = false`, lookup fails with `Found blueprint is not trustworthy.`.
