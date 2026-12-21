// parse args, call lib, print errors
use std::process::ExitCode;

use better_clone::core::plan::Plan;
use better_clone::source::RetrieveResult;

fn main() -> ExitCode {
    better_clone::app::update::cleanup_old_binary();
    match better_clone::frontend::cli::parse() {
        Ok(better_clone::frontend::cli::Command::Help) => {
            print!("{}", better_clone::frontend::cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(better_clone::frontend::cli::Command::Version) => {
            println!("better-clone {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(better_clone::frontend::cli::Command::Update) => better_clone::app::update::run_update(),
        Ok(better_clone::frontend::cli::Command::Config(args)) => {
            better_clone::app::config::run(&args.variable, args.value.as_deref());
            ExitCode::SUCCESS
        }
        Ok(better_clone::frontend::cli::Command::Run(cli)) => {
            let update_status = better_clone::frontend::ui::start_activity("Checking for updates…");
            let pending_update = better_clone::app::update::check_for_update();
            update_status.finish_with("You're on the latest version.");
            if let Some(latest) = pending_update {
                eprintln!(
                    "A new version is available: {latest} (you have {})",
                    env!("CARGO_PKG_VERSION")
                );
                eprintln!("Run `better-clone --update` to update.");
                return ExitCode::from(1);
            }
            match better_clone::core::repo_ref::RepoRef::parse(&cli.link) {
                Ok(repo) => {
                    let search_status =
                        better_clone::frontend::ui::start_status("Searching for blueprint…");
                    let (result, origin) =
                        better_clone::source::retrieve_blueprint_with_origin(&repo);
                    search_status.finish_with("Blueprint search completed.");
                    match result {
                        RetrieveResult::Found(blueprint) => {
                            let message = match origin {
                                Some(better_clone::source::BlueprintOrigin::InRepo) => {
                                    "Blueprint loaded from repository"
                                }
                                Some(better_clone::source::BlueprintOrigin::Supabase) => {
                                    "Blueprint loaded from registry"
                                }
                                _ => {
                                    "Trustworthy blueprint not found. Default blueprint loaded (clone only)"
                                }
                            };
                            better_clone::frontend::ui::print_status(message);
                            match better_clone::core::blueprint::parse(&blueprint) {
                                Ok(plan) => run_plan(plan),
                                Err(err) => {
                                    eprintln!("error: {err}");
                                    ExitCode::from(1)
                                }
                            }
                        }
                        RetrieveResult::NotFound => {
                            eprintln!("error: blueprint not found");
                            ExitCode::from(1)
                        }
                        RetrieveResult::Err(err) => {
                            eprintln!("error: {err}");
                            ExitCode::from(1)
                        }
                    }
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        Err(err) => {
            eprintln!("error: {err}\n\n{}", better_clone::frontend::cli::HELP);
            ExitCode::from(2)
        }
    }
}

fn run_plan(plan: Plan) -> ExitCode {
    match better_clone::frontend::ui::confirm_plan(&plan) {
        Ok(true) => match better_clone::executor::execute(plan.clone()) {
            Ok(()) => {
                println!(
                    "Clone and setup completed successfully. Thank you for using better-clone."
                );
                if let Some(after_msg) = &plan.meta.after_msg {
                    println!();
                    better_clone::frontend::ui::print_meta_note(after_msg);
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
