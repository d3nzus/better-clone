use better_clone::core::blueprint::{self, Meta, Requirement, Step};

#[test]
fn parses_sample_blueprint() {
    let plan = blueprint::parse(include_str!("sample_blueprint.toml")).unwrap();

    assert_eq!(plan.repo, "github.com/example/web-app");
    assert_eq!(
        plan.commit.as_deref(),
        Some("a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2")
    );
    assert_eq!(
        plan.meta,
        Meta {
            description: Some("Sample".to_string()),
            before_msg: Some(
                "This will clone the sample web app and prepare local configuration.".to_string()
            ),
            after_msg: Some(
                "Setup complete. Follow the project README to start developing.".to_string()
            ),
        }
    );
    assert_eq!(
        plan.requirements,
        vec![Requirement {
            tool: "node".to_string(),
            min_version: Some("22".to_string()),
        }]
    );
    assert_eq!(
        plan.steps,
        vec![
            Step::Verify,
            Step::Clone,
            Step::Install,
            Step::CopyFile {
                from: ".env.example".to_string(),
                to: ".env".to_string(),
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
    assert_eq!(plan.meta, Meta::default());
    assert_eq!(
        plan.steps,
        vec![Step::Run {
            command: "echo hello".to_string(),
            optional: false,
        }]
    );
}

#[test]
fn parses_requirements() {
    let plan = blueprint::parse(
        r#"
repo = "github.com/example/web-app"

requirements = [
    { tool = "cargo" },
    { tool = "git", min_version = "2.0.0" },
    { tool = "git", min_version = "2.0.0" },
]

[[steps]]
type = "clone"
"#,
    )
    .unwrap();

    assert_eq!(
        plan.requirements,
        vec![
            Requirement {
                tool: "cargo".to_string(),
                min_version: None,
            },
            Requirement {
                tool: "git".to_string(),
                min_version: Some("2.0.0".to_string()),
            },
            Requirement {
                tool: "git".to_string(),
                min_version: Some("2.0.0".to_string()),
            },
        ]
    );
    assert_eq!(plan.steps, vec![Step::Verify, Step::Clone]);
}

#[test]
fn rejects_explicit_verify_step() {
    let err = blueprint::parse(
        r#"
repo = "github.com/example/web-app"

[[steps]]
type = "verify"
"#,
    )
    .unwrap_err();

    assert!(err.contains("verify"), "{err}");
}

#[test]
fn rejects_requirement_tools_that_look_like_paths() {
    for tool in [
        "./scripts/evil.sh",
        "scripts\\evil.bat",
        "../evil",
        "/usr/bin/env",
        "evil tool",
        "-evil",
        ".hidden",
    ] {
        let blueprint = format!(
            r#"
repo = "github.com/example/web-app"

requirements = [
    {{ tool = '{tool}' }},
]

[[steps]]
type = "clone"
"#
        );
        let err = blueprint::parse(&blueprint).unwrap_err();
        assert!(err.contains("invalid requirement tool"), "{tool}: {err}");
    }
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
