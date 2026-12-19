// CLI argument definitions
use pico_args::Arguments;

pub const HELP: &str = "
Usage:
  better-clone <Repository Link>    Clone repository
  better-clone -u, --update         Update to the latest version
  better-clone -h, --help           View help
  better-clone -v, -V, --version    View version
";

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub link: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Run(Cli),
    Update,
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

    if args.contains(["-u", "--update"]) {
        return Ok(Command::Update);
    }

    let first = match args.opt_free_from_str::<String>() {
        Ok(Some(value)) => value,
        Ok(None) => return Err("missing required argument: <link>".to_string()),
        Err(err) => return Err(format!("invalid argument: {err}")),
    };

    if let Some(leftover) = args.finish().first() {
        return Err(format!(
            "unexpected argument: {}",
            leftover.to_string_lossy()
        ));
    }

    Ok(Command::Run(Cli { link: first }))
}
