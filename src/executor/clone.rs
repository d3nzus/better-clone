use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::app::{config, github};

pub(super) fn clone_dir(repo: &str) -> &str {
    let trimmed = repo.trim_end_matches(['/', '\\']);
    let name = Path::new(trimmed)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(trimmed);
    let name = name.rsplit(['\\', ':']).next().unwrap_or(name);
    name.strip_suffix(".git").unwrap_or(name)
}

pub(super) fn clone_repo(repo: &str) -> Result<String, String> {
    let dir = clone_dir(repo);
    let is_ssh = repo.starts_with("git@") || repo.starts_with("ssh://");

    if repo.starts_with("https://github.com/") {
        if let Some(token) = config::github_token() {
            return clone_https_with_token(repo, dir, &token);
        }
    }

    let status = Command::new("git")
        .arg("clone")
        .arg(repo)
        .arg(dir)
        .status()
        .map_err(|err| format!("failed to run git clone {repo}: {err}"))?;

    if !status.success() {
        return Err(clone_failure_message(repo, &status.to_string(), is_ssh));
    }

    Ok(dir.to_string())
}

fn clone_https_with_token(repo: &str, dir: &str, token: &str) -> Result<String, String> {
    let mut command = Command::new("git");
    command.arg("clone").arg(repo).arg(dir).stdin(Stdio::null());
    for (key, value) in github::git_auth_env(token, github::existing_git_config_count()) {
        command.env(key, value);
    }

    let output = command
        .output()
        .map_err(|err| format!("failed to run git clone {repo}: {err}"))?;

    if !output.status.success() {
        let details = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .replace(token, "[redacted]");
        if github::is_auth_failure(&details) {
            return Err(format!(
                "GitHub rejected the clone of {repo}. Check that your configured github_token is valid and has read access to this repository. Update it with `better-clone --config github_token <token>`."
            ));
        }
        return Err(format!(
            "git clone {repo} failed with {}: {}",
            output.status,
            details.trim()
        ));
    }

    let _ = io::stderr().write_all(&output.stderr);
    Ok(dir.to_string())
}

fn clone_failure_message(repo: &str, status: &str, is_ssh: bool) -> String {
    if is_ssh {
        format!(
            "git clone {repo} failed with {status}. Check that your SSH key is loaded and has access to the repository, or use an HTTPS link with `better-clone --config github_token <token>`."
        )
    } else {
        format!(
            "git clone {repo} failed with {status}. If this is a private repository, run `better-clone --config github_token <token>` or use an SSH link."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::clone_dir;

    #[test]
    fn extracts_clone_directory_name() {
        assert_eq!(
            clone_dir("https://github.com/example/web-app.git"),
            "web-app"
        );
        assert_eq!(clone_dir("https://github.com/example/web-app/"), "web-app");
        assert_eq!(clone_dir("https://github.com/example/web-app"), "web-app");
        assert_eq!(clone_dir("git@github.com:example/web-app.git"), "web-app");
        assert_eq!(
            clone_dir("ssh://git@github.com/example/web-app.git"),
            "web-app"
        );
        assert_eq!(clone_dir("git@github.com:web-app.git"), "web-app");
        assert_eq!(clone_dir(r"C:\Users\example\web-app.git"), "web-app");
        assert_eq!(clone_dir("/tmp/example/web-app.git"), "web-app");
    }
}
