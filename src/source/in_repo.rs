use crate::app::github;
use crate::core::repo_ref::RepoRef;
use crate::source::RetrieveResult;

const BLUEPRINT_FILE: &str = "better-clone.toml";

pub fn blueprint_url(repo_ref: &RepoRef) -> String {
    format!(
        "https://raw.githubusercontent.com/{}/main/{BLUEPRINT_FILE}",
        repo_ref.slug()
    )
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    let url = blueprint_url(repo_ref);
    let response = github::with_auth(ureq::get(&url)).call();

    match response {
        Ok(response) => match response.into_string() {
            Ok(blueprint) => RetrieveResult::Found(blueprint),
            Err(err) => {
                RetrieveResult::Err(format!("failed to read in-repo blueprint response: {err}"))
            }
        },
        Err(ureq::Error::Status(404, _)) => RetrieveResult::NotFound,
        Err(ureq::Error::Status(code, response)) if code == 401 || code == 403 => {
            let _ = response.into_string();
            RetrieveResult::Err(format!(
                "GitHub authentication failed for github.com/{} (status {code}). {}",
                repo_ref.slug(),
                github::TOKEN_HINT
            ))
        }
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            RetrieveResult::Err(format!("in-repo request failed with status {code}: {body}"))
        }
        Err(err) => RetrieveResult::Err(format!("in-repo request failed: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_raw_blueprint_url() {
        let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
        assert_eq!(
            blueprint_url(&repo),
            "https://raw.githubusercontent.com/example/web-app/main/better-clone.toml"
        );
    }
}
