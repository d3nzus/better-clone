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
