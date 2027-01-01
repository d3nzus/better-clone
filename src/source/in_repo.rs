use crate::app::github;
use crate::core::repo_ref::{Provider, RepoRef};
use crate::source::RetrieveResult;

const BLUEPRINT_FILES: [&str; 2] = ["postclone.toml", "better-clone.toml"];

pub fn blueprint_url(repo_ref: &RepoRef) -> String {
    blueprint_urls(repo_ref)
        .into_iter()
        .next()
        .expect("at least one blueprint URL candidate")
}

fn blueprint_urls(repo_ref: &RepoRef) -> Vec<String> {
    let mut urls = Vec::new();
    for file in BLUEPRINT_FILES {
        urls.extend(blueprint_urls_for_file(repo_ref, file));
    }
    urls
}

fn blueprint_urls_for_file(repo_ref: &RepoRef, file: &str) -> Vec<String> {
    let host = repo_ref.authority();
    let slug = repo_ref.slug();
    match repo_ref.provider() {
        Provider::GitHub => {
            vec![format!(
                "https://raw.githubusercontent.com/{slug}/main/{file}"
            )]
        }
        Provider::GitLab => {
            vec![format!("https://{host}/{slug}/-/raw/main/{file}")]
        }
        Provider::Bitbucket => {
            vec![format!("https://{host}/{slug}/raw/main/{file}")]
        }
        Provider::Codeberg => {
            vec![format!("https://{host}/{slug}/raw/branch/main/{file}")]
        }
        Provider::Generic => vec![
            // Gitea / Forgejo raw file layout.
            format!("https://{host}/{slug}/raw/branch/main/{file}"),
            // Self-hosted GitLab and other providers using the `/-/raw/` layout.
            format!("https://{host}/{slug}/-/raw/main/{file}"),
        ],
        Provider::SourceHut => {
            vec![format!("https://{host}/{slug}/blob/main/{file}")]
        }
        Provider::AzureDevOps => {
            let (org, project) = repo_ref
                .owner
                .split_once('/')
                .unwrap_or((repo_ref.owner.as_str(), ""));
            vec![format!(
                "https://dev.azure.com/{org}/{project}/_apis/git/repositories/{}/items?path=/{file}&versionDescriptor.version=main&download=true&api-version=7.0",
                repo_ref.name
            )]
        }
    }
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    for url in blueprint_urls(repo_ref) {
        match retrieve_blueprint_from_url(repo_ref, &url) {
            RetrieveResult::NotFound => continue,
            result => return result,
        }
    }
    RetrieveResult::NotFound
}

fn retrieve_blueprint_from_url(repo_ref: &RepoRef, url: &str) -> RetrieveResult {
    let request = ureq::get(url);
    let request = if repo_ref.provider() == Provider::GitHub {
        github::with_auth(request)
    } else {
        request
    };
    let response = request.call();

    match response {
        Ok(response) => {
            if is_login_html(repo_ref, response.header("content-type")) {
                return RetrieveResult::NotFound;
            }
            match response.into_string() {
                Ok(blueprint) => RetrieveResult::Found(blueprint),
                Err(err) => {
                    RetrieveResult::Err(format!("failed to read in-repo blueprint response: {err}"))
                }
            }
        }
        Err(ureq::Error::Status(404, _)) => RetrieveResult::NotFound,
        Err(ureq::Error::Status(code, response)) if code == 401 || code == 403 => {
            let _ = response.into_string();
            auth_failure_result(repo_ref, code)
        }
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            RetrieveResult::Err(format!("in-repo request failed with status {code}: {body}"))
        }
        Err(err) => RetrieveResult::Err(format!("in-repo request failed: {err}")),
    }
}

fn auth_failure_result(repo_ref: &RepoRef, code: u16) -> RetrieveResult {
    if repo_ref.provider() == Provider::GitHub {
        RetrieveResult::Err(format!(
            "GitHub authentication failed for github.com/{} (status {code}). {}",
            repo_ref.slug(),
            github::TOKEN_HINT
        ))
    } else {
        // Non-GitHub providers have no token configuration here, so an auth
        // failure just means the in-repo blueprint is unavailable and lookup
        // should continue to the registry/default blueprint.
        RetrieveResult::NotFound
    }
}

fn is_login_html(repo_ref: &RepoRef, content_type: Option<&str>) -> bool {
    repo_ref.provider() != Provider::GitHub
        && content_type.is_some_and(|value| {
            value
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("text/html")
        })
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

    #[test]
    fn tries_gitea_and_gitlab_layouts_for_generic_hosts() {
        let repo = RepoRef::parse("https://git.example.com/owner/web-app").unwrap();
        assert_eq!(
            blueprint_urls(&repo),
            vec![
                "https://git.example.com/owner/web-app/raw/branch/main/postclone.toml",
                "https://git.example.com/owner/web-app/-/raw/main/postclone.toml",
                "https://git.example.com/owner/web-app/raw/branch/main/better-clone.toml",
                "https://git.example.com/owner/web-app/-/raw/main/better-clone.toml",
            ]
        );
    }

    #[test]
    fn falls_back_to_legacy_blueprint_filename() {
        let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
        assert_eq!(
            blueprint_urls(&repo),
            vec![
                "https://raw.githubusercontent.com/example/web-app/main/postclone.toml",
                "https://raw.githubusercontent.com/example/web-app/main/better-clone.toml",
            ]
        );
    }

    #[test]
    fn treats_non_github_auth_failures_as_missing_blueprints() {
        let gitlab = RepoRef::parse("https://gitlab.com/example/web-app").unwrap();
        assert_eq!(auth_failure_result(&gitlab, 401), RetrieveResult::NotFound);
        assert_eq!(auth_failure_result(&gitlab, 403), RetrieveResult::NotFound);

        let github = RepoRef::parse("https://github.com/example/web-app").unwrap();
        assert!(matches!(
            auth_failure_result(&github, 401),
            RetrieveResult::Err(_)
        ));
    }

    #[test]
    fn ignores_non_github_login_pages() {
        let gitlab = RepoRef::parse("https://gitlab.com/example/web-app").unwrap();
        let github = RepoRef::parse("https://github.com/example/web-app").unwrap();

        assert!(is_login_html(&gitlab, Some("text/html; charset=utf-8")));
        assert!(!is_login_html(&gitlab, Some("text/plain")));
        assert!(!is_login_html(&gitlab, None));
        assert!(!is_login_html(&github, Some("text/html")));
    }
}
