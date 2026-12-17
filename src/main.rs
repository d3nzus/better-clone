// parse args, call lib, print errors
use std::process::ExitCode;

use better_clone::plan::Plan;
use better_clone::source::RetrieveResult;

fn main() -> ExitCode {
    better_clone::update::cleanup_old_binary();
    match better_clone::cli::parse() {
        Ok(better_clone::cli::Command::Help) => {
            print!("{}", better_clone::cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(better_clone::cli::Command::Version) => {
            println!("better-clone {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(better_clone::cli::Command::Update) => better_clone::update::run_update(),
        Ok(better_clone::cli::Command::Run(cli)) => {
            if better_clone::update::check_for_update() {
                return ExitCode::from(1);
            }
            match better_clone::repo_ref::RepoRef::parse(&cli.link) {
                Ok(repo) => match better_clone::source::retrieve_blueprint(&repo) {
                    RetrieveResult::Found(blueprint) => {
                        println!("Loading blueprint..");
                        match better_clone::blueprint::parse(&blueprint) {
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
                },
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        Err(err) => {
            eprintln!("error: {err}\n\n{}", better_clone::cli::HELP);
            ExitCode::from(2)
        }
    }
}

fn run_plan(plan: Plan) -> ExitCode {
    match better_clone::ui::confirm_plan(&plan) {
        Ok(true) => match better_clone::executor::execute(plan) {
            Ok(()) => {
                println!("Clone completed successfully.");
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
