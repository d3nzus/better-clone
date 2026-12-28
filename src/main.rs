// parse args, dispatch commands, map errors to exit codes
use std::process::ExitCode;

use better_clone::app::{config, run, update};
use better_clone::frontend::cli::{self, Command};
use better_clone::source::supabase;

fn main() -> ExitCode {
    supabase::init();
    update::cleanup_old_binary();
    match cli::parse() {
        Ok(Command::Help) => {
            print!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("better-clone {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Update) => update::run_update(),
        Ok(Command::Config(args)) => match config::run(&args.variable, args.value.as_deref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(1)
            }
        },
        Ok(Command::Run(cli)) => run::run(cli),
        Err(err) => {
            eprintln!("error: {err}\n\n{}", cli::HELP);
            ExitCode::from(2)
        }
    }
}
