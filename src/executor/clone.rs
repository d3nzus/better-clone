use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::app::{config, github};
use crate::core::blueprint::CloneOptions;

pub(super) fn clone_dir(repo: &str) -> &str {
    let trimmed = repo.trim_end_matches(['/', '\\']);
    let name = Path::new(trimmed)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(trimmed);
    let name = name.rsplit(['\\', ':']).next().unwrap_or(name);
    name.strip_suffix(".git").unwrap_or(name)
}

pub(super) fn clone_repo(repo: &str, options: &CloneOptions) -> Result<String, String> {
    let dir = clone_dir(repo);
    let is_ssh = repo.starts_with("git@") || repo.starts_with("ssh://");

    if repo.starts_with("https://github.com/") {
        if let Some(token) = config::github_token() {
            return clone_https_with_token(repo, dir, options, &token);
        }
    }

    let mut command = Command::new("git");
    command.arg("clone");
    add_clone_args(&mut command, options);
    let status = command
        .arg(repo)
        .arg(dir)
        .status()
        .map_err(|err| format!("failed to run git clone {repo}: {err}"))?;

    if !status.success() {
        return Err(clone_failure_message(repo, &status.to_string(), is_ssh));
    }

    Ok(dir.to_string())
}

fn add_clone_args(command: &mut Command, options: &CloneOptions) {
    if options.blobless {
        command.arg("--filter=blob:none");
    }
    if let Some(depth) = options.depth {
        command.arg("--depth").arg(depth.to_string());
    }
    if let Some(branch) = &options.branch {
        command.arg("--branch").arg(branch);
    }
}

fn clone_https_with_token(
    repo: &str,
    dir: &str,
    options: &CloneOptions,
    token: &str,
) -> Result<String, String> {
    let mut command = Command::new("git");
    command.arg("clone");
    add_clone_args(&mut command, options);
    command.arg(repo).arg(dir).stdin(Stdio::null());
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
                "GitHub rejected the clone of {repo}. Check that your configured github_token is valid and has read access to this repository. Update it with `postclone --config github_token <token>`."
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

pub fn validate_branch(repo: &str, branch: &str) -> Result<(), String> {
    let target = format!("refs/heads/{branch}");
    let mut command = Command::new("git");
    command
        .arg("ls-remote")
        .arg("--heads")
        .arg(repo)
        .arg(&target)
        .stdin(Stdio::null());

    let token = if repo.starts_with("https://github.com/") {
        config::github_token()
    } else {
        None
    };
    if let Some(token) = &token {
        for (key, value) in github::git_auth_env(token, github::existing_git_config_count()) {
            command.env(key, value);
        }
    }

    let output = command
        .output()
        .map_err(|err| format!("failed to check branch `{branch}` in {repo}: {err}"))?;
    if !output.status.success() {
        let details = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let details = match &token {
            Some(token) => details.replace(token, "[redacted]"),
            None => details,
        };
        if token.is_some() && github::is_auth_failure(&details) {
            return Err(format!(
                "GitHub rejected the branch check for {repo}. Check that your configured github_token is valid and has read access to this repository. Update it with `postclone --config github_token <token>`."
            ));
        }
        let details = details.trim();
        return Err(if details.is_empty() {
            format!(
                "failed to check branch `{branch}` in {repo}: {}",
                output.status
            )
        } else {
            format!("failed to check branch `{branch}` in {repo}: {details}")
        });
    }

    let refs = String::from_utf8_lossy(&output.stdout);
    let exists = refs
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(target.as_str()));
    if exists {
        Ok(())
    } else {
        Err(format!("branch `{branch}` does not exist in {repo}"))
    }
}

fn clone_failure_message(repo: &str, status: &str, is_ssh: bool) -> String {
    if is_ssh {
        format!(
            "git clone {repo} failed with {status}. Check that your SSH key is loaded and has access to the repository, or use an HTTPS link with `postclone --config github_token <token>`."
        )
    } else {
        format!(
            "git clone {repo} failed with {status}. If this is a private repository, run `postclone --config github_token <token>` or use an SSH link."
        )
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::{add_clone_args, clone_dir};
    use crate::core::blueprint::CloneOptions;

    #[test]
    fn adds_default_blobless_filter() {
        let mut command = Command::new("git");
        add_clone_args(&mut command, &CloneOptions::default());
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, vec!["--filter=blob:none"]);
    }

    #[test]
    fn full_clone_omits_filter() {
        let mut command = Command::new("git");
        let options = CloneOptions {
            blobless: false,
            depth: Some(1),
            branch: Some("dev".to_string()),
        };
        add_clone_args(&mut command, &options);
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, vec!["--depth", "1", "--branch", "dev"]);
    }

    #[test]
    fn combines_blobless_depth_and_branch() {
        let mut command = Command::new("git");
        let options = CloneOptions {
            blobless: true,
            depth: Some(5),
            branch: Some("main".to_string()),
        };
        add_clone_args(&mut command, &options);
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec!["--filter=blob:none", "--depth", "5", "--branch", "main"]
        );
    }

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
