use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::app::config;
use crate::core::repo_ref::{Provider, RepoRef};
use crate::source::RetrieveResult;

const BLUEPRINTS_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/blueprints";
const APP_CONFIG_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/app_config";
const VERSION_SYNTAX_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/version_syntax";
const INSTALL_SYNTAX_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/install_syntax";
const TOOL_FILES_URL: &str = "https://ootwuvokusnaynactdnm.supabase.co/rest/v1/tool_files";
const EMBEDDED_KEY: Option<&str> = option_env!("SUPABASE_PUBLIC_KEY");
const DEFAULT_PUBLIC_KEY: &str = "sb_publishable_2mhdeu8LBGPi2T1gUq06GA_N6-dY0do";

#[derive(Deserialize)]
struct ConfigRow {
    value: String,
}

static PUBLIC_KEY: OnceLock<Option<String>> = OnceLock::new();

fn load_public_key() -> Option<String> {
    dotenvy::dotenv().ok();
    std::env::var("SUPABASE_PUBLIC_KEY")
        .ok()
        .or_else(|| EMBEDDED_KEY.map(str::to_string))
        .or_else(|| Some(DEFAULT_PUBLIC_KEY.to_string()))
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
}

fn public_key() -> Option<String> {
    PUBLIC_KEY.get_or_init(load_public_key).clone()
}

/// Resolve the Supabase key from the startup working directory before any step
/// can change the current directory into a cloned repository.
pub fn init() {
    let _ = public_key();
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
struct ToolFileRow {
    tool_name: String,
    tool_file: String,
}

/// Fetch every row from the `tool_files` table and map file names to tool names.
pub fn tool_files() -> Result<HashMap<String, String>, String> {
    let key = public_key().ok_or_else(|| "supabase public key is not configured".to_string())?;
    let url = format!("{TOOL_FILES_URL}?select=tool_name,tool_file");
    let response = ureq::get(&url)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .call()
        .map_err(|err| match err {
            ureq::Error::Status(code, response) => {
                let body = response.into_string().unwrap_or_default();
                format!("supabase tool_files request failed with status {code}: {body}")
            }
            err => format!("supabase tool_files request failed: {err}"),
        })?;
    let rows: Vec<ToolFileRow> = response
        .into_json()
        .map_err(|err| format!("failed to parse supabase tool_files response: {err}"))?;

    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let tool_name = row.tool_name.trim().to_string();
            let tool_file = row.tool_file.trim().to_string();
            if tool_name.is_empty() || tool_file.is_empty() {
                None
            } else {
                Some((tool_name, tool_file))
            }
        })
        .collect())
}

#[derive(Deserialize)]
struct BlueprintRow {
    #[serde(rename = "blueprint-string")]
    blueprint_string: String,
    trustworthy: bool,
}

fn registry_author(repo_ref: &RepoRef) -> String {
    match repo_ref.provider() {
        Provider::GitHub => repo_ref.owner.clone(),
        _ => format!("{}/{}", repo_ref.authority(), repo_ref.owner),
    }
}

fn author_repo_url(repo_ref: &RepoRef) -> String {
    format!(
        "{BLUEPRINTS_URL}?author=eq.{}&repo-name=eq.{}&select=blueprint-string,trustworthy&order=trustworthy.desc&limit=1",
        registry_author(repo_ref),
        repo_ref.name
    )
}

fn fallback_author_filter(repo_ref: &RepoRef) -> String {
    match repo_ref.provider() {
        Provider::GitHub => "author=not.like.*/*".to_string(),
        _ => format!("author=like.{}/*", repo_ref.authority()),
    }
}

fn fallback_repo_url(repo_ref: &RepoRef) -> String {
    format!(
        "{BLUEPRINTS_URL}?repo-name=eq.{}&trustworthy=eq.true&{}&select=blueprint-string,trustworthy&order=author.asc&limit=1",
        repo_ref.name,
        fallback_author_filter(repo_ref)
    )
}

fn resolve_exact_row(rows: Vec<BlueprintRow>, trust_mode: bool) -> Option<RetrieveResult> {
    let row = rows.into_iter().next()?;
    if !row.trustworthy && !trust_mode {
        Some(RetrieveResult::Untrustworthy)
    } else {
        Some(RetrieveResult::Found(row.blueprint_string))
    }
}

fn resolve_fallback_row(rows: Vec<BlueprintRow>) -> RetrieveResult {
    rows.into_iter()
        .find(|row| row.trustworthy)
        .map(|row| RetrieveResult::Found(row.blueprint_string))
        .unwrap_or(RetrieveResult::NotFound)
}

fn upload_payload(repo_ref: &RepoRef, blueprint_string: &str) -> serde_json::Value {
    serde_json::json!({
        "author": registry_author(repo_ref),
        "repo-name": repo_ref.name.as_str(),
        "blueprint-string": blueprint_string,
        "trustworthy": false,
    })
}

pub fn upload_blueprint(repo_ref: &RepoRef, blueprint_string: &str) -> Result<(), String> {
    let key = public_key().ok_or_else(|| "supabase public key is not configured".to_string())?;
    let payload = upload_payload(repo_ref, blueprint_string);

    match ureq::post(BLUEPRINTS_URL)
        .set("apikey", &key)
        .set("Authorization", &format!("Bearer {key}"))
        .set("Prefer", "return=minimal")
        .send_json(payload)
    {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            Err(format!("supabase upload failed with status {code}: {body}"))
        }
        Err(err) => Err(format!("supabase upload failed: {err}")),
    }
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    let Some(key) = public_key() else {
        return RetrieveResult::NotFound;
    };

    let fetch = |url: &str| -> Result<Vec<BlueprintRow>, RetrieveResult> {
        let response = ureq::get(url)
            .set("apikey", &key)
            .set("Authorization", &format!("Bearer {key}"))
            .call();

        match response {
            Ok(response) => match response.into_json() {
                Ok(rows) => Ok(rows),
                Err(err) => Err(RetrieveResult::Err(format!(
                    "failed to parse supabase response: {err}"
                ))),
            },
            Err(ureq::Error::Status(code, response)) => {
                let body = response.into_string().unwrap_or_default();
                Err(RetrieveResult::Err(format!(
                    "supabase request failed with status {code}: {body}"
                )))
            }
            Err(err) => Err(RetrieveResult::Err(format!(
                "supabase request failed: {err}"
            ))),
        }
    };

    // Check both author and repo first.
    let exact_rows = match fetch(&author_repo_url(repo_ref)) {
        Ok(rows) => rows,
        Err(err) => return err,
    };
    if let Some(result) = resolve_exact_row(exact_rows, config::trust()) {
        return result;
    }

    // Fall back to a trusted blueprint with the same repo name, supporting forks
    // published under a different author.
    let fallback_rows = match fetch(&fallback_repo_url(repo_ref)) {
        Ok(rows) => rows,
        Err(err) => return err,
    };
    resolve_fallback_row(fallback_rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(blueprint: &str, trustworthy: bool) -> BlueprintRow {
        BlueprintRow {
            blueprint_string: blueprint.to_string(),
            trustworthy,
        }
    }

    #[test]
    fn builds_blueprint_lookup_urls() {
        let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
        assert_eq!(
            author_repo_url(&repo),
            format!(
                "{BLUEPRINTS_URL}?author=eq.example&repo-name=eq.web-app&select=blueprint-string,trustworthy&order=trustworthy.desc&limit=1"
            )
        );
        assert_eq!(
            fallback_repo_url(&repo),
            format!(
                "{BLUEPRINTS_URL}?repo-name=eq.web-app&trustworthy=eq.true&author=not.like.*/*&select=blueprint-string,trustworthy&order=author.asc&limit=1"
            )
        );
    }

    #[test]
    fn scopes_blueprint_lookup_urls_by_host() {
        let github = RepoRef::parse("https://github.com/example/web-app").unwrap();
        let gitlab = RepoRef::parse("https://gitlab.com/example/web-app").unwrap();
        let generic = RepoRef::parse("https://git.example.com:3000/example/web-app").unwrap();

        assert_ne!(author_repo_url(&github), author_repo_url(&gitlab));
        assert_eq!(
            author_repo_url(&gitlab),
            format!(
                "{BLUEPRINTS_URL}?author=eq.gitlab.com/example&repo-name=eq.web-app&select=blueprint-string,trustworthy&order=trustworthy.desc&limit=1"
            )
        );
        assert_eq!(
            fallback_repo_url(&gitlab),
            format!(
                "{BLUEPRINTS_URL}?repo-name=eq.web-app&trustworthy=eq.true&author=like.gitlab.com/*&select=blueprint-string,trustworthy&order=author.asc&limit=1"
            )
        );
        assert_eq!(
            author_repo_url(&generic),
            format!(
                "{BLUEPRINTS_URL}?author=eq.git.example.com:3000/example&repo-name=eq.web-app&select=blueprint-string,trustworthy&order=trustworthy.desc&limit=1"
            )
        );
        assert_eq!(
            fallback_repo_url(&generic),
            format!(
                "{BLUEPRINTS_URL}?repo-name=eq.web-app&trustworthy=eq.true&author=like.git.example.com:3000/*&select=blueprint-string,trustworthy&order=author.asc&limit=1"
            )
        );

        assert_eq!(
            upload_payload(&gitlab, "blueprint")["author"],
            "gitlab.com/example"
        );
        assert_eq!(upload_payload(&github, "blueprint")["author"], "example");
    }

    #[test]
    fn resolves_exact_rows_according_to_trust_mode() {
        let rows = vec![row("blueprint", false)];
        assert_eq!(
            resolve_exact_row(rows, false),
            Some(RetrieveResult::Untrustworthy)
        );

        let rows = vec![row("blueprint", false)];
        assert_eq!(
            resolve_exact_row(rows, true),
            Some(RetrieveResult::Found("blueprint".to_string()))
        );

        assert_eq!(resolve_exact_row(Vec::new(), false), None);
    }

    #[test]
    fn fallback_only_accepts_trustworthy_rows() {
        assert_eq!(
            resolve_fallback_row(vec![row("blueprint", true)]),
            RetrieveResult::Found("blueprint".to_string())
        );
        assert_eq!(
            resolve_fallback_row(vec![row("blueprint", false)]),
            RetrieveResult::NotFound
        );
        assert_eq!(resolve_fallback_row(Vec::new()), RetrieveResult::NotFound);
    }
}
