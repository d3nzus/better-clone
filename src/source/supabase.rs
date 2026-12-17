use crate::repo_ref::RepoRef;
use serde::Deserialize;

use super::RetrieveResult;

const BLUEPRINTS_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints";
const EMBEDDED_KEY: Option<&str> = option_env!("SUPABASE_PUBLIC_KEY");

#[derive(Deserialize)]
struct BlueprintRow {
    #[serde(rename = "blueprint-string")]
    blueprint_string: String,
    trustworthy: bool,
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    dotenvy::dotenv().ok();
    let key = match std::env::var("SUPABASE_PUBLIC_KEY")
        .ok()
        .or_else(|| EMBEDDED_KEY.map(str::to_string))
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
    {
        Some(key) => key,
        None => return RetrieveResult::NotFound,
    };

    let url = format!(
        "{BLUEPRINTS_URL}?author=eq.{}&repo-name=eq.{}&select=blueprint-string,trustworthy&limit=1",
        repo_ref.owner, repo_ref.name
    );

    let response = ureq::get(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call();

    let rows: Vec<BlueprintRow> = match response {
        Ok(response) => match response.into_json() {
            Ok(rows) => rows,
            Err(err) => {
                return RetrieveResult::Err(format!("failed to parse supabase response: {err}"));
            }
        },
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            return RetrieveResult::Err(format!(
                "supabase request failed with status {code}: {body}"
            ));
        }
        Err(err) => {
            return RetrieveResult::Err(format!("supabase request failed: {err}"));
        }
    };

    let Some(row) = rows.into_iter().next() else {
        return RetrieveResult::NotFound;
    };

    if !row.trustworthy {
        return RetrieveResult::Err("Found blueprint is not trustworthy.".to_string());
    }

    println!("Trustworthy blueprint found in registry.");
    RetrieveResult::Found(row.blueprint_string)
}
