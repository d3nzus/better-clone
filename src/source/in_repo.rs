use crate::app::github;
use crate::core::repo_ref::{Provider, RepoRef};
use crate::source::RetrieveResult;

const BLUEPRINT_FILE: &str = "postclone.toml";

pub fn blueprint_url(repo_ref: &RepoRef) -> String {
    let host = repo_ref.authority();
    let slug = repo_ref.slug();
    match repo_ref.provider() {
        Provider::GitHub => {
            format!("https://raw.githubusercontent.com/{slug}/main/{BLUEPRINT_FILE}")
        }
        Provider::GitLab => {
            format!("https://{host}/{slug}/-/raw/main/{BLUEPRINT_FILE}")
        }
        Provider::Bitbucket => format!("https://{host}/{slug}/raw/main/{BLUEPRINT_FILE}"),
        Provider::Codeberg | Provider::Generic => {
            format!("https://{host}/{slug}/raw/branch/main/{BLUEPRINT_FILE}")
        }
        Provider::SourceHut => format!("https://{host}/{slug}/blob/main/{BLUEPRINT_FILE}"),
        Provider::AzureDevOps => {
            let (org, project) = repo_ref
                .owner
                .split_once('/')
                .unwrap_or((repo_ref.owner.as_str(), ""));
            format!(
                "https://dev.azure.com/{org}/{project}/_apis/git/repositories/{}/items?path=/{BLUEPRINT_FILE}&versionDescriptor.version=main&download=true&api-version=7.0",
                repo_ref.name
            )
        }
    }
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    let url = blueprint_url(repo_ref);
    let request = ureq::get(&url);
    let request = if repo_ref.provider() == Provider::GitHub {
        github::with_auth(request)
    } else {
        request
    };
    let response = request.call();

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
            if repo_ref.provider() == Provider::GitHub {
                RetrieveResult::Err(format!(
                    "GitHub authentication failed for github.com/{} (status {code}). {}",
                    repo_ref.slug(),
                    github::TOKEN_HINT
                ))
            } else {
                RetrieveResult::Err(format!(
                    "authentication failed for {} (status {code})",
                    repo_ref.repo_id()
                ))
            }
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
            "https://raw.githubusercontent.com/example/web-app/main/postclone.toml"
        );
    }

    #[test]
    fn builds_provider_specific_blueprint_urls() {
        let gitlab = RepoRef::parse("https://gitlab.com/example/web-app").unwrap();
        assert_eq!(
            blueprint_url(&gitlab),
            "https://gitlab.com/example/web-app/-/raw/main/postclone.toml"
        );

        let bitbucket = RepoRef::parse("https://bitbucket.org/example/web-app").unwrap();
        assert_eq!(
            blueprint_url(&bitbucket),
            "https://bitbucket.org/example/web-app/raw/main/postclone.toml"
        );

        let codeberg = RepoRef::parse("https://codeberg.org/example/web-app").unwrap();
        assert_eq!(
            blueprint_url(&codeberg),
            "https://codeberg.org/example/web-app/raw/branch/main/postclone.toml"
        );
    }
}
