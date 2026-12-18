use crate::repo_ref::RepoRef;
use serde::Deserialize;

use super::RetrieveResult;

const BLUEPRINTS_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints";
const APP_CONFIG_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/app_config";
const VERSION_SYNTAX_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/version_syntax";
const INSTALL_SYNTAX_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/install_syntax";
const EMBEDDED_KEY: Option<&str> = option_env!("SUPABASE_PUBLIC_KEY");
const DEFAULT_PUBLIC_KEY: &str = "sb_publishable_2mhdeu8LBGPi2T1gUq06GA_N6-dY0do";

#[derive(Deserialize)]
struct ConfigRow {
    value: String,
}

fn public_key() -> Option<String> {
    dotenvy::dotenv().ok();
    std::env::var("SUPABASE_PUBLIC_KEY")
        .ok()
        .or_else(|| EMBEDDED_KEY.map(str::to_string))
        .or_else(|| Some(DEFAULT_PUBLIC_KEY.to_string()))
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
}

pub fn latest_version() -> Option<String> {
    let key = public_key()?;
    let url = format!("{APP_CONFIG_URL}?key=eq.latest_version&select=value&limit=1");
    let response = ureq::get(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call()
        .ok()?;
    let rows: Vec<ConfigRow> = response.into_json().ok()?;
    rows.into_iter()
        .next()
        .map(|row| row.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[derive(Deserialize)]
struct VersionSyntaxRow {
    syntax: String,
}

pub fn version_syntax(tool: &str) -> Option<String> {
    let key = public_key()?;
    let url = format!("{VERSION_SYNTAX_URL}?tool=eq.{tool}&select=syntax&limit=1");
    let response = ureq::get(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call()
        .ok()?;
    let rows: Vec<VersionSyntaxRow> = response.into_json().ok()?;
    rows.into_iter()
        .next()
        .map(|row| row.syntax.trim().to_string())
        .filter(|syntax| !syntax.is_empty())
}

#[derive(Deserialize)]
struct InstallSyntaxRow {
    syntax: String,
}

pub fn install_syntax(tool: &str, platform: &str) -> Option<String> {
    let key = public_key()?;
    let url =
        format!("{INSTALL_SYNTAX_URL}?tool=eq.{tool}&platform=eq.{platform}&select=syntax&limit=1");
    let response = ureq::get(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call()
        .ok()?;
    let rows: Vec<InstallSyntaxRow> = response.into_json().ok()?;
    rows.into_iter()
        .next()
        .map(|row| row.syntax.trim().to_string())
        .filter(|syntax| !syntax.is_empty())
}

#[derive(Deserialize)]
struct BlueprintRow {
    #[serde(rename = "blueprint-string")]
    blueprint_string: String,
    trustworthy: bool,
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    let Some(key) = public_key() else {
        return RetrieveResult::NotFound;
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

    RetrieveResult::Found(row.blueprint_string)
}
