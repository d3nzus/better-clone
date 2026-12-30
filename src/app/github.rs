use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::app::config;

pub const TOKEN_HINT: &str = "Run `better-clone --config github_token <token>` with a token that has read access to the repository.";

pub fn has_token() -> bool {
    config::github_token().is_some()
}

pub fn with_auth(request: ureq::Request) -> ureq::Request {
    match config::github_token() {
        Some(token) => request.set("Authorization", &format!("Bearer {token}")),
        None => request,
    }
}

/// Environment variables that configure git to send the token as an HTTP
/// Authorization header for github.com. The token stays out of the clone URL,
/// command-line arguments, and git config on disk.
pub fn git_auth_env(token: &str, existing_count: usize) -> Vec<(String, String)> {
    let credentials = STANDARD.encode(format!("x-access-token:{token}"));
    vec![
        (
            "GIT_CONFIG_COUNT".to_string(),
            (existing_count + 1).to_string(),
        ),
        (
            format!("GIT_CONFIG_KEY_{existing_count}"),
            "http.https://github.com/.extraheader".to_string(),
        ),
        (
            format!("GIT_CONFIG_VALUE_{existing_count}"),
            format!("AUTHORIZATION: basic {credentials}"),
        ),
        ("GIT_TERMINAL_PROMPT".to_string(), "0".to_string()),
    ]
}

pub fn existing_git_config_count() -> usize {
    std::env::var("GIT_CONFIG_COUNT")
        .ok()
        .and_then(|count| count.trim().parse().ok())
        .unwrap_or(0)
}

pub fn is_rate_limit_response(status: u16, body: &str) -> bool {
    if status == 429 {
        return true;
    }
    if status != 403 {
        return false;
    }
    let body = body.to_ascii_lowercase();
    ["rate limit", "abuse detection"]
        .iter()
        .any(|needle| body.contains(needle))
}

pub fn is_auth_failure(output: &str) -> bool {
    let output = output.to_ascii_lowercase();
    [
        "authentication failed",
        "could not read username",
        "could not read password",
        "invalid username or token",
        "repository not found",
        "permission to",
        "http 401",
        "http 403",
        "returned error: 401",
        "returned error: 403",
        "support for password authentication was removed",
    ]
    .iter()
    .any(|needle| output.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_basic_auth_headers() {
        let env = git_auth_env("secret-token", 0);
        let map = env.into_iter().collect::<std::collections::HashMap<_, _>>();
        assert_eq!(map.get("GIT_CONFIG_COUNT").unwrap(), "1");
        assert_eq!(
            map.get("GIT_CONFIG_KEY_0").unwrap(),
            "http.https://github.com/.extraheader"
        );
        assert_eq!(
            map.get("GIT_CONFIG_VALUE_0").unwrap(),
            "AUTHORIZATION: basic eC1hY2Nlc3MtdG9rZW46c2VjcmV0LXRva2Vu"
        );
        assert_eq!(map.get("GIT_TERMINAL_PROMPT").unwrap(), "0");
    }

    #[test]
    fn preserves_existing_git_config_entries() {
        let env = git_auth_env("token", 2);
        let map = env.into_iter().collect::<std::collections::HashMap<_, _>>();
        assert_eq!(map.get("GIT_CONFIG_COUNT").unwrap(), "3");
        assert!(map.contains_key("GIT_CONFIG_KEY_2"));
        assert!(map.contains_key("GIT_CONFIG_VALUE_2"));
    }

    #[test]
    fn distinguishes_rate_limits_from_auth_failures() {
        assert!(is_rate_limit_response(
            403,
            r#"{"message":"API rate limit exceeded for 1.2.3.4."}"#
        ));
        assert!(is_rate_limit_response(
            403,
            r#"{"message":"You have exceeded a secondary rate limit."}"#
        ));
        assert!(is_rate_limit_response(
            403,
            r#"{"message":"You have triggered an abuse detection mechanism."}"#
        ));
        assert!(is_rate_limit_response(429, ""));
        assert!(!is_rate_limit_response(
            403,
            r#"{"message":"Resource not accessible by personal access token"}"#
        ));
        assert!(!is_rate_limit_response(401, "Bad credentials"));
    }

    #[test]
    fn detects_authentication_failures() {
        assert!(is_auth_failure(
            "remote: Invalid username or token. Password authentication is not supported."
        ));
        assert!(is_auth_failure(
            "fatal: could not read Username for 'https://github.com'"
        ));
        assert!(is_auth_failure(
            "remote: Repository not found.\nfatal: repository not found"
        ));
        assert!(!is_auth_failure("fatal: destination path already exists"));
    }
}
