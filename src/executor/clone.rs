use std::process::Command;

pub(super) fn clone_url(repo: &str) -> String {
    if repo.starts_with("github.com/") {
        format!("https://{repo}")
    } else {
        repo.to_string()
    }
}

pub(super) fn clone_dir(repo: &str) -> &str {
    let segment = repo
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(repo);
    segment.strip_suffix(".git").unwrap_or(segment)
}

pub(super) fn clone_repo(repo: &str) -> Result<String, String> {
    let dir = clone_dir(repo);
    let status = Command::new("git")
        .arg("clone")
        .arg(repo)
        .arg(dir)
        .status()
        .map_err(|err| format!("failed to run git clone {repo}: {err}"))?;

    if !status.success() {
        return Err(format!("git clone {repo} failed with {status}"));
    }

    Ok(dir.to_string())
}

#[cfg(test)]
mod tests {
    use super::clone_url;

    #[test]
    fn prefixes_github_host_paths() {
        assert_eq!(
            clone_url("github.com/example/web-app"),
            "https://github.com/example/web-app"
        );
        assert_eq!(
            clone_url("https://github.com/example/web-app.git"),
            "https://github.com/example/web-app.git"
        );
    }
}
