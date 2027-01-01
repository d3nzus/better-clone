use std::collections::HashMap;

use crate::app::github;
use crate::core::repo_ref::{Provider, RepoRef};
use crate::source::supabase;
use serde::Deserialize;

const GITHUB_API: &str = "https://api.github.com";

#[derive(Debug, Deserialize)]
struct RepoTree {
    tree: Vec<TreeEntry>,
}

#[derive(Debug, Deserialize)]
struct TreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
}

pub fn tree_url(repo_ref: &RepoRef) -> String {
    format!(
        "{GITHUB_API}/repos/{}/git/trees/HEAD?recursive=1",
        repo_ref.slug()
    )
}

/// Fetch the repository file list from the GitHub trees API.
pub fn list_repo_files(repo_ref: &RepoRef) -> Result<Vec<String>, String> {
    if repo_ref.provider() != Provider::GitHub {
        return Err(format!(
            "blueprint inference is only supported for GitHub repositories (got {})",
            repo_ref.repo_id()
        ));
    }

    let url = tree_url(repo_ref);
    let request = github::with_auth(
        ureq::get(&url)
            .set("Accept", "application/vnd.github+json")
            .set("User-Agent", "postclone"),
    );
    let response = request.call();

    let response = match response {
        Ok(response) => response,
        Err(ureq::Error::Status(code, response)) if code == 401 || code == 403 || code == 429 => {
            let body = response.into_string().unwrap_or_default();
            if github::is_rate_limit_response(code, &body) {
                return Err(format!(
                    "GitHub API rate limit exceeded for github.com/{} (status {code}). Try again later or configure github_token to raise the limit.",
                    repo_ref.slug()
                ));
            }
            return Err(format!(
                "GitHub authentication failed for github.com/{} (status {code}). {}",
                repo_ref.slug(),
                github::TOKEN_HINT
            ));
        }
        Err(ureq::Error::Status(404, response)) if !github::has_token() => {
            let _ = response.into_string();
            return Err(format!(
                "GitHub tree request failed with status 404. Private repositories require a configured github_token. {}",
                github::TOKEN_HINT
            ));
        }
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            return Err(format!(
                "GitHub tree request failed with status {code}: {body}"
            ));
        }
        Err(err) => return Err(format!("GitHub tree request failed: {err}")),
    };

    let body = response
        .into_string()
        .map_err(|err| format!("failed to read GitHub tree response: {err}"))?;
    let tree: RepoTree = serde_json::from_str(&body)
        .map_err(|err| format!("failed to parse GitHub tree response: {err}"))?;

    Ok(tree
        .tree
        .into_iter()
        .filter(|entry| entry.kind == "blob")
        .map(|entry| entry.path)
        .collect())
}

/// Look up a repository file in the `tool_files` map.
///
/// Returns the mapped tool name when the file is a known key, or `Ok(None)`
/// when it is not.
pub fn crosscheck_file(
    file: &str,
    tool_files: &HashMap<String, String>,
) -> Result<Option<String>, String> {
    if let Some(tool) = tool_files.get(file) {
        return Ok(Some(tool.clone()));
    }

    let basename = file.rsplit(['/', '\\']).next().unwrap_or(file);
    Ok(tool_files.get(basename).cloned())
}

fn render_blueprint(repo_ref: &RepoRef, inferred_requirements: &[String]) -> String {
    let mut blueprint = format!("schema = 1\nrepo = \"{}\"\n", repo_ref.repo_id());
    if !inferred_requirements.is_empty() {
        blueprint.push_str("\nrequirements = [\n");
        for tool in inferred_requirements {
            let quoted = toml::Value::String(tool.clone()).to_string();
            blueprint.push_str(&format!("    {{ tool = {quoted} }},\n"));
        }
        blueprint.push_str("]\n");
    }
    blueprint.push_str(
        "\n[meta]\ndescription = \"Inferred blueprint\"\nbefore_msg = \"This blueprint was inferred from project files and may not be accurate. Review the plan before continuing.\"\n",
    );
    blueprint.push_str("\n[[steps]]\ntype = \"clone\"\n");
    blueprint
}

fn infer_blueprint_from(
    repo_ref: &RepoRef,
    repo_files: &[String],
    tool_files: &HashMap<String, String>,
) -> Result<String, String> {
    let mut inferred_requirements = Vec::new();
    for repo_file in repo_files {
        if let Some(tool) = crosscheck_file(repo_file, tool_files)? {
            if !inferred_requirements.contains(&tool) {
                inferred_requirements.push(tool);
            }
        }
    }

    Ok(render_blueprint(repo_ref, &inferred_requirements))
}

pub fn infer_blueprint(repo_ref: &RepoRef) -> Result<String, String> {
    let repo_files = list_repo_files(repo_ref)?;
    let tool_files = supabase::tool_files()?;
    infer_blueprint_from(repo_ref, &repo_files, &tool_files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_github_tree_url() {
        let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
        assert_eq!(
            tree_url(&repo),
            "https://api.github.com/repos/example/web-app/git/trees/HEAD?recursive=1"
        );
    }

    #[test]
    fn crosschecks_repo_files_against_tool_files() {
        let tool_files = HashMap::from([
            ("Cargo.toml".to_string(), "Rust".to_string()),
            ("package.json".to_string(), "node".to_string()),
        ]);

        assert_eq!(
            crosscheck_file("Cargo.toml", &tool_files),
            Ok(Some("Rust".to_string()))
        );
        assert_eq!(
            crosscheck_file("frontend/package.json", &tool_files),
            Ok(Some("node".to_string()))
        );
        assert_eq!(crosscheck_file("README.md", &tool_files), Ok(None));
    }

    #[test]
    fn infers_requirements_from_repo_files() {
        let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
        let tool_files = HashMap::from([
            ("Cargo.toml".to_string(), "Rust".to_string()),
            ("package.json".to_string(), "node".to_string()),
        ]);
        let repo_files = vec![
            "README.md".to_string(),
            "Cargo.toml".to_string(),
            "web/package.json".to_string(),
            "Cargo.toml".to_string(),
        ];

        let blueprint = infer_blueprint_from(&repo, &repo_files, &tool_files).unwrap();
        assert_eq!(
            blueprint,
            "schema = 1\nrepo = \"github.com/example/web-app\"\n\nrequirements = [\n    { tool = \"Rust\" },\n    { tool = \"node\" },\n]\n\n[meta]\ndescription = \"Inferred blueprint\"\nbefore_msg = \"This blueprint was inferred from project files and may not be accurate. Review the plan before continuing.\"\n\n[[steps]]\ntype = \"clone\"\n"
        );

        let parsed = crate::core::blueprint::Blueprint::parse(&blueprint).unwrap();
        let tools: Vec<_> = parsed
            .requirements
            .iter()
            .map(|requirement| requirement.tool.as_str())
            .collect();
        assert_eq!(tools, vec!["Rust", "node"]);
    }

    #[test]
    #[ignore = "requires a configured github_token with access to the private repository"]
    fn lists_files_for_postclone_repo() {
        let repo = RepoRef::parse("https://github.com/d3nzus/postclone").unwrap();
        let files = list_repo_files(&repo).unwrap();

        assert!(files.contains(&"Cargo.toml".to_string()));
        assert!(files.contains(&"README.md".to_string()));
        assert!(files.contains(&"src/main.rs".to_string()));
    }
}
