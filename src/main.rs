// parse args, call lib, print errors
use std::process::ExitCode;

fn main() -> ExitCode {
    match better_clone::cli::parse() {
        Ok(better_clone::cli::Command::Help) => {
            print!("{}", better_clone::cli::HELP);
            ExitCode::SUCCESS
        }
        Ok(better_clone::cli::Command::Version) => {
            println!("better-clone {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(better_clone::cli::Command::Run(cli)) => {
            match better_clone::repo_ref::RepoRef::parse(&cli.link) {
                Ok(_repo) => ExitCode::SUCCESS,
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
