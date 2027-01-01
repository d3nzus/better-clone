use std::process::ExitCode;

use crate::app::update;
use crate::core::blueprint;
use crate::core::blueprint::CloneOptions;
use crate::core::plan::Plan;
use crate::core::repo_ref::RepoRef;
use crate::executor;
use crate::frontend::cli::Cli;
use crate::frontend::ui;
use crate::source::{self, BlueprintOrigin};

pub fn run(cli: Cli) -> ExitCode {
    match RepoRef::parse(&cli.link) {
        Ok(repo) => run_repo(&repo, cli.clone_options),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run_repo(repo: &RepoRef, clone_options: CloneOptions) -> ExitCode {
    let update_status = ui::start_activity("Checking for updates…");
    let pending_update = update::check_for_update();
    update_status.finish_with("Checking complete.");
    if let Some(latest) = pending_update {
        eprintln!(
            "A new version is available: {latest} (you have {})",
            env!("CARGO_PKG_VERSION")
        );
        eprintln!("Run `postclone --update` to update.");
        return ExitCode::from(1);
    }

    if let Some(branch) = &clone_options.branch {
        let branch_status = ui::start_activity(&format!("Checking branch `{branch}`…"));
        match executor::validate_branch(&repo.clone_url(), branch) {
            Ok(()) => branch_status.finish_with(&format!("Branch `{branch}` found.")),
            Err(err) => {
                branch_status.clear();
                eprintln!("error: {err}");
                return ExitCode::from(1);
            }
        }
    }

    let search_status = ui::start_status("Searching for blueprint…");
    let retrieved = source::retrieve_blueprint_with_origin(repo);
    search_status.finish_with("Blueprint search completed.");

    let retrieved = match retrieved {
        Ok(retrieved) => retrieved,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };

    let message = match retrieved.origin {
        BlueprintOrigin::InRepo => "Blueprint loaded from repository",
        BlueprintOrigin::Supabase => "Blueprint loaded from registry",
        BlueprintOrigin::Inferred => {
            "Trustworthy blueprint not found. Blueprint inferred from repository files"
        }
        BlueprintOrigin::Default => {
            "Trustworthy blueprint not found. Default blueprint loaded (clone only)"
        }
    };
    ui::print_status(message);

    let mut plan = match blueprint::parse(&retrieved.blueprint) {
        Ok(plan) => plan,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };
    pin_plan_repo(&mut plan, repo);
    plan.clone_options = clone_options;

    let default_blueprint = (matches!(
        retrieved.origin,
        BlueprintOrigin::Default | BlueprintOrigin::Inferred
    ) && retrieved.should_upload)
        .then_some((repo, retrieved.blueprint.as_str()));
    run_plan(plan, default_blueprint)
}

fn pin_plan_repo(plan: &mut Plan, repo: &RepoRef) {
    plan.repo = repo.repo_id();
    plan.clone_url = repo.clone_url();
}

fn run_plan(plan: Plan, default_blueprint: Option<(&RepoRef, &str)>) -> ExitCode {
    match ui::confirm_plan(&plan) {
        Ok(true) => match executor::execute(plan.clone()) {
            Ok(()) => {
                println!("Clone and setup completed successfully. Thank you for using postclone.");
                if let Some(after_msg) = &plan.meta.after_msg {
                    println!();
                    ui::print_meta_note(after_msg);
                }
                if let Some((repo, blueprint)) = default_blueprint {
                    if let Err(err) = source::upload_default_blueprint(repo, blueprint) {
                        ui::print_warning(&format!("failed to upload default blueprint: {err}"));
                    }
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(1)
            }
        },
        Ok(false) => {
            println!("cancelled clone.");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_plan_repo_to_requested_repo() {
        let repo = RepoRef::parse("https://github.com/fork/web-app").unwrap();
        let mut plan = blueprint::parse(
            "\
schema = 1
repo = \"github.com/upstream/web-app\"

[[steps]]
type = \"clone\"
",
        )
        .unwrap();

        pin_plan_repo(&mut plan, &repo);

        assert_eq!(plan.repo, "github.com/fork/web-app");
        assert_eq!(plan.clone_url, "https://github.com/fork/web-app.git");
    }

    #[test]
    fn pins_ssh_clone_url_without_normalizing_to_https() {
        let repo = RepoRef::parse("git@github.com:fork/web-app").unwrap();
        let mut plan = blueprint::parse(
            "\
schema = 1
repo = \"github.com/upstream/web-app\"

[[steps]]
type = \"clone\"
",
        )
        .unwrap();

        pin_plan_repo(&mut plan, &repo);

        assert_eq!(plan.repo, "github.com/fork/web-app");
        assert_eq!(plan.clone_url, "git@github.com:fork/web-app.git");
    }
}
