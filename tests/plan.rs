use postclone::core::blueprint::CloneOptions;
use postclone::core::blueprint::{Meta, Requirement, Step};
use postclone::core::plan::Plan;

#[test]
fn generates_preview_matching_sample() {
    let plan = Plan {
        repo: "github.com/example/cli-tool".to_string(),
        clone_url: "https://github.com/example/cli-tool".to_string(),
        clone_options: CloneOptions::default(),
        commit: Some("0123456".to_string()),
        meta: Meta::default(),
        requirements: vec![],
        steps: vec![
            Step::Clone,
            Step::Install,
            Step::Run {
                command: "./scripts/gen-config.sh".to_string(),
                optional: false,
            },
        ],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

postclone will:
    1. Clone github.com/example/cli-tool at 0123456 (default)
    2. Install dependencies
    3. Run: ./scripts/gen-config.sh        [high risk]
"
    );
}

#[test]
fn preview_handles_remaining_steps_and_missing_commit() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        clone_url: "https://github.com/example/web-app".to_string(),
        clone_options: CloneOptions::default(),
        commit: None,
        meta: Meta::default(),
        requirements: vec![],
        steps: vec![
            Step::Clone,
            Step::CopyFile {
                from: ".env.example".to_string(),
                to: ".env".to_string(),
            },
            Step::DockerBuild {
                tag: "web-app:dev".to_string(),
                optional: true,
            },
        ],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

postclone will:
    1. Clone github.com/example/web-app (default)
    2. Copy .env.example to .env
    3. Build docker image web-app:dev
"
    );
}

#[test]
fn preview_verifies_requirements_before_steps() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        clone_url: "https://github.com/example/web-app".to_string(),
        clone_options: CloneOptions::default(),
        commit: None,
        meta: Meta::default(),
        requirements: vec![
            Requirement {
                tool: "node".to_string(),
                min_version: Some("22".to_string()),
            },
            Requirement {
                tool: "pnpm".to_string(),
                min_version: Some("10".to_string()),
            },
            Requirement {
                tool: "docker".to_string(),
                min_version: None,
            },
        ],
        steps: vec![Step::Verify, Step::Clone, Step::Install],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

postclone will:
    1. Verify dependencies and install if necessary (node 22, pnpm 10, docker)
    2. Clone github.com/example/web-app (default)
    3. Install dependencies
"
    );
}

#[test]
fn preview_shows_clone_options() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        clone_url: "https://github.com/example/web-app".to_string(),
        clone_options: CloneOptions {
            blobless: false,
            depth: Some(1),
            branch: Some("dev".to_string()),
        },
        commit: None,
        meta: Meta::default(),
        requirements: vec![],
        steps: vec![Step::Clone],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

postclone will:
    1. Clone github.com/example/web-app (full, depth 1, branch dev)


            Nothing else will run.
            "
    );
}

#[test]
fn preview_omits_verification_without_requirements() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        clone_url: "https://github.com/example/web-app".to_string(),
        clone_options: CloneOptions::default(),
        commit: None,
        meta: Meta::default(),
        requirements: vec![],
        steps: vec![Step::Clone, Step::Install],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

postclone will:
    1. Clone github.com/example/web-app (default)
    2. Install dependencies
"
    );
}

#[test]
fn preview_shows_description_then_before_msg_before_steps() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        clone_url: "https://github.com/example/web-app".to_string(),
        clone_options: CloneOptions::default(),
        commit: None,
        meta: Meta {
            description: Some("Sample web app".to_string()),
            before_msg: Some("This will set up the project locally.".to_string()),
            after_msg: Some("All done.".to_string()),
        },
        requirements: vec![],
        steps: vec![Step::Clone, Step::Install],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

Sample web app

Note from blueprint author:
This will set up the project locally.

postclone will:
    1. Clone github.com/example/web-app (default)
    2. Install dependencies
"
    );
}
