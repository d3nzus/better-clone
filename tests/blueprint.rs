use better_clone::blueprint::{self, Step};

#[test]
fn parses_sample_blueprint() {
    let plan = blueprint::parse(include_str!("../docs/sample_blueprint.toml")).unwrap();

    assert_eq!(plan.repo, "github.com/example/web-app");
    assert_eq!(
        plan.commit.as_deref(),
        Some("a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2")
    );
    assert_eq!(
        plan.steps,
        vec![
            Step::Clone,
            Step::Install {
                manager: "npm".to_string(),
            },
            Step::CopyFile {
                from: ".env.example".to_string(),
                to: ".env".to_string(),
                overwrite: false,
            },
            Step::DockerBuild {
                tag: "web-app:dev".to_string(),
                optional: true,
            },
        ]
    );
}

#[test]
fn parses_run_step() {
    let plan = blueprint::parse(
        r#"
repo = "github.com/example/web-app"

[[steps]]
type = "run"
command = "echo hello"
"#,
    )
    .unwrap();

    assert_eq!(plan.commit, None);
    assert_eq!(
        plan.steps,
        vec![Step::Run {
            command: "echo hello".to_string(),
            optional: false,
        }]
    );
}

#[test]
fn rejects_unknown_step_type() {
    let err = blueprint::parse(
        r#"
repo = "github.com/example/web-app"

[[steps]]
type = "delete_everything"
"#,
    )
    .unwrap_err();

    assert!(err.contains("delete_everything"), "{err}");
}

#[test]
fn requires_repo() {
    let err = blueprint::parse(
        r#"
[[steps]]
type = "clone"
"#,
    )
    .unwrap_err();

    assert!(err.contains("repo"), "{err}");
}
