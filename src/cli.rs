// CLI argument definitions
use pico_args::Arguments;

pub const HELP: &str = "
Usage:
  better-clone <Repository Link>    Clone Repository
  better-clone -h, --help           View Help
  better-clone -v, -V, --version    View version
";

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub link: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Run(Cli),
    Help,
    Version,
}

pub fn parse() -> Result<Command, String> {
    parse_from(Arguments::from_env())
}

pub fn parse_from(mut args: Arguments) -> Result<Command, String> {
    if args.contains(["-h", "--help"]) {
        return Ok(Command::Help);
    }

    if args.contains(["-v", "--version"]) || args.contains("-V") {
        return Ok(Command::Version);
    }

    let link = match args.free_from_str::<String>() {
        Ok(link) => link,
        Err(pico_args::Error::MissingArgument) => {
            return Err("missing required argument: <link>".to_string());
        }
        Err(err) => return Err(format!("invalid <link>: {err}")),
    };

    if let Some(leftover) = args.finish().first() {
        return Err(format!(
            "unexpected argument: {}",
            leftover.to_string_lossy()
        ));
    }

    Ok(Command::Run(Cli { link }))
}
