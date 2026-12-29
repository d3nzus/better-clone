use crate::app::github;
use crate::core::repo_ref::RepoRef;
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
    let url = tree_url(repo_ref);
    let request = github::with_auth(
        ureq::get(&url)
            .set("Accept", "application/vnd.github+json")
            .set("User-Agent", "better-clone"),
    );
    let response = request.call();

    let response = match response {
        Ok(response) => response,
        Err(ureq::Error::Status(code, response)) if code == 401 || code == 403 => {
            let _ = response.into_string();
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

// Currently stubbed; returns an error until blueprint inference is implemented.
pub fn infer_blueprint(_repo_ref: &RepoRef) -> Result<String, String> {
    Err("blueprint inference is not implemented yet".to_string())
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
    #[ignore = "requires a configured github_token with access to the private repository"]
    fn lists_files_for_better_clone_repo() {
        let repo = RepoRef::parse("https://github.com/d3nzus/better-clone").unwrap();
        let files = list_repo_files(&repo).unwrap();

        assert!(files.contains(&"Cargo.toml".to_string()));
        assert!(files.contains(&"README.md".to_string()));
        assert!(files.contains(&"src/main.rs".to_string()));
    }
}
