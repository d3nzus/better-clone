// CLI argument definitions
use pico_args::Arguments;

pub const HELP: &str = "
Usage:
  better-clone <Repository Link>    Clone repository
  better-clone config <variable> [value]
                                    View or set a config variable
  better-clone -u, --update         Update to the latest version
  better-clone -h, --help           View help
  better-clone -v, -V, --version    View version
";

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub link: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConfigArgs {
    pub variable: String,
    pub value: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Run(Cli),
    Config(ConfigArgs),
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

    if args.contains("--config") {
        return parse_config(args);
    }

    let first = match args.opt_free_from_str::<String>() {
        Ok(Some(value)) => value,
        Ok(None) => return Err("missing required argument: <link>".to_string()),
        Err(err) => return Err(format!("invalid argument: {err}")),
    };

    if first == "--config" {
        return parse_config(args);
    }

    if let Some(leftover) = args.finish().first() {
        return Err(format!(
            "unexpected argument: {}",
            leftover.to_string_lossy()
        ));
    }

    Ok(Command::Run(Cli { link: first }))
}

fn parse_config(mut args: Arguments) -> Result<Command, String> {
    let variable = match args.opt_free_from_str::<String>() {
        Ok(Some(value)) => value,
        Ok(None) => return Err("missing config variable: <variable>".to_string()),
        Err(err) => return Err(format!("invalid argument: {err}")),
    };

    let value = match args.opt_free_from_str::<String>() {
        Ok(value) => value,
        Err(err) => return Err(format!("invalid argument: {err}")),
    };

    if let Some(leftover) = args.finish().first() {
        return Err(format!(
            "unexpected argument: {}",
            leftover.to_string_lossy()
        ));
    }

    Ok(Command::Config(ConfigArgs { variable, value }))
}
