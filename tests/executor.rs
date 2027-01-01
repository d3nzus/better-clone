use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use postclone::core::blueprint::CloneOptions;
use postclone::core::blueprint::{Meta, Step};
use postclone::core::plan::Plan;
use postclone::executor;

#[test]
fn executes_clone_step() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "postclone-executor-test-{}-{nonce}",
        std::process::id()
    ));
    let source = base.join("source.git");
    let work = base.join("work");
    fs::create_dir_all(&work).unwrap();

    let init = Command::new("git")
        .args(["init", "--bare"])
        .arg(&source)
        .status()
        .unwrap();
    assert!(init.success());

    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();

    let plan = Plan {
        repo: source.to_string_lossy().into_owned(),
        clone_url: source.to_string_lossy().into_owned(),
        clone_options: CloneOptions::default(),
        commit: None,
        meta: Meta::default(),
        requirements: vec![],
        steps: vec![Step::Clone],
    };
    let result = executor::execute(plan);

    std::env::set_current_dir(&original_dir).unwrap();

    result.unwrap();
    assert!(work.join("source").exists());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn validates_remote_branch_existence() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "postclone-branch-test-{}-{nonce}",
        std::process::id()
    ));
    let repo = base.join("repo");
    fs::create_dir_all(&repo).unwrap();

    let init = Command::new("git")
        .args(["init", "-b", "main"])
        .arg(&repo)
        .status()
        .unwrap();
    assert!(init.success());
    fs::write(repo.join("README.md"), "test\n").unwrap();
    for args in [
        vec!["-C", repo.to_str().unwrap(), "add", "."],
        vec![
            "-C",
            repo.to_str().unwrap(),
            "-c",
            "user.name=Postclone Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-m",
            "init",
        ],
        vec!["-C", repo.to_str().unwrap(), "branch", "feature/x"],
    ] {
        let status = Command::new("git").args(args).status().unwrap();
        assert!(status.success());
    }

    let repo_url = repo.to_string_lossy();
    assert!(executor::validate_branch(&repo_url, "main").is_ok());
    assert!(executor::validate_branch(&repo_url, "feature/x").is_ok());

    let err = executor::validate_branch(&repo_url, "missing").unwrap_err();
    assert!(err.contains("does not exist"), "unexpected error: {err}");

    let _ = fs::remove_dir_all(&base);
}
