use better_clone::blueprint::Step;
use better_clone::plan::Plan;

#[test]
fn generates_preview_matching_sample() {
    let plan = Plan {
        repo: "github.com/example/cli-tool".to_string(),
        commit: Some("0123456".to_string()),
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
