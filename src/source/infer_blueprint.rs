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
    let response = ureq::get(&url)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", "better-clone")
        .call();

    let response = match response {
        Ok(response) => response,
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
}
