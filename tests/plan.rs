use better_clone::blueprint::{Requirement, Step};
use better_clone::plan::Plan;

#[test]
fn generates_preview_matching_sample() {
    let plan = Plan {
        repo: "github.com/example/cli-tool".to_string(),
        commit: Some("0123456".to_string()),
        requirements: vec![],
        steps: vec![
            Step::Clone,
            Step::Install {
                manager: "cargo".to_string(),
            },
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

better-clone will:
    1. clone github.com/example/cli-tool at 0123456
    2. install dependencies with cargo
    3. run: ./scripts/gen-config.sh        [high risk]
"
    );
}

#[test]
fn preview_handles_remaining_steps_and_missing_commit() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        commit: None,
        requirements: vec![],
        steps: vec![
            Step::Clone,
            Step::CopyFile {
                from: ".env.example".to_string(),
                to: ".env".to_string(),
                overwrite: false,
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

better-clone will:
    1. clone github.com/example/web-app
    2. copy .env.example to .env
    3. build docker image web-app:dev
"
    );
}

#[test]
fn preview_summarizes_requirements_in_verify_step() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        commit: None,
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
        steps: vec![
            Step::Clone,
            Step::Verify,
            Step::Install {
                manager: "pnpm".to_string(),
            },
        ],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

better-clone will:
    1. clone github.com/example/web-app
    2. verify dependencies and install if necessary (node 22, pnpm 10, docker)
    3. install dependencies with pnpm
"
    );
}

#[test]
fn preview_hides_verify_step_without_requirements() {
    let plan = Plan {
        repo: "github.com/example/web-app".to_string(),
        commit: None,
        requirements: vec![],
        steps: vec![
            Step::Clone,
            Step::Verify,
            Step::Install {
                manager: "pnpm".to_string(),
            },
        ],
    };

    assert_eq!(
        plan.generate_preview(),
        "\
Blueprint loaded.

better-clone will:
    1. clone github.com/example/web-app
    2. install dependencies with pnpm
"
    );
}
