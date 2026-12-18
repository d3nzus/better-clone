use std::path::Path;
use std::process::Command;

pub(super) fn clone_url(repo: &str) -> String {
    if repo.starts_with("github.com/") {
        format!("https://{repo}")
    } else {
        repo.to_string()
    }
}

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
    use super::{clone_dir, clone_url};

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

    #[test]
    fn extracts_clone_directory_name() {
        assert_eq!(
            clone_dir("https://github.com/example/web-app.git"),
            "web-app"
        );
        assert_eq!(clone_dir("https://github.com/example/web-app/"), "web-app");
        assert_eq!(clone_dir("git@github.com:example/web-app.git"), "web-app");
        assert_eq!(clone_dir("git@github.com:web-app.git"), "web-app");
        assert_eq!(clone_dir(r"C:\Users\example\web-app.git"), "web-app");
        assert_eq!(clone_dir("/tmp/example/web-app.git"), "web-app");
    }
}
