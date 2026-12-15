// runs steps
use std::process::Command;

use crate::blueprint::Step;
use crate::plan::Plan;

pub fn execute(plan: Plan) -> Result<(), String> {
    for step in &plan.steps {
        match step {
            Step::Clone => clone_repo(&clone_url(&plan.repo))?,
            Step::Install { .. }
            | Step::CopyFile { .. }
            | Step::DockerBuild { .. }
            | Step::Run { .. } => {}
        }
    }

    Ok(())
}

fn clone_url(repo: &str) -> String {
    if repo.starts_with("github.com/") {
        format!("https://{repo}")
    } else {
        repo.to_string()
    }
}

fn clone_repo(repo: &str) -> Result<(), String> {
    let status = Command::new("git")
        .arg("clone")
        .arg(repo)
        .status()
        .map_err(|err| format!("failed to run git clone {repo}: {err}"))?;

    if !status.success() {
        return Err(format!("git clone {repo} failed with {status}"));
    }

    Ok(())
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
