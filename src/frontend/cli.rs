// CLI argument definitions
use pico_args::Arguments;

use crate::core::blueprint::CloneOptions;

pub const HELP: &str = "
Usage:
  postclone <Repository Link> [options]  Clone repository
  postclone --config <variable> [value]  View or set a config variable
  postclone -u, --update                 Update to the latest version
  postclone -h, --help                   View help
  postclone -v, -V, --version            View version

Clone options:
  --full, --no-blobless                  Clone full blob history (default is blobless)
  --depth <n>                            Create a shallow clone with depth <n>
  -b, --branch <name>                    Clone and check out <name>
";

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub link: String,
    pub clone_options: CloneOptions,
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
    // Parse option/value pairs before scanning for command flags so values such
    // as `--branch -h` cannot be mistaken for `-h`/`-u`/`--config`.
    let clone_options = parse_clone_options(&mut args)?;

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

    if let Some(leftover) = args.finish().first() {
        return Err(format!(
            "unexpected argument: {}",
            leftover.to_string_lossy()
        ));
    }

    Ok(Command::Run(Cli {
        link: first,
        clone_options,
    }))
}

fn parse_clone_options(args: &mut Arguments) -> Result<CloneOptions, String> {
    let blobless = !(args.contains("--full") || args.contains("--no-blobless"));

    let depth = match args.opt_value_from_str::<_, u64>("--depth") {
        Ok(depth) => depth,
        Err(err) => return Err(format!("invalid value for --depth: {err}")),
    };
    if depth == Some(0) {
        return Err("--depth must be a positive integer".to_string());
    }

    let branch = match args.opt_value_from_str::<_, String>("-b") {
        Ok(Some(branch)) => Some(branch),
        Ok(None) => match args.opt_value_from_str::<_, String>("--branch") {
            Ok(branch) => branch,
            Err(err) => return Err(format!("invalid value for --branch: {err}")),
        },
        Err(err) => return Err(format!("invalid value for --branch: {err}")),
    };
    if let Some(branch) = &branch {
        if branch.is_empty() {
            return Err("--branch requires a non-empty branch name".to_string());
        }
        if branch.starts_with('-') {
            return Err(format!(
                "invalid branch name `{branch}`: must not start with `-`"
            ));
        }
        if !is_valid_branch_name(branch) {
            return Err(format!("invalid branch name `{branch}`"));
        }
    }

    Ok(CloneOptions {
        blobless,
        depth,
        branch,
    })
}

fn is_valid_branch_name(branch: &str) -> bool {
    !branch.is_empty()
        && branch != "@"
        && !branch.starts_with('/')
        && !branch.ends_with('/')
        && !branch.ends_with('.')
        && !branch.contains("..")
        && !branch.contains("//")
        && !branch.contains("@{")
        && branch
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
        && !branch.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || matches!(character, '~' | '^' | ':' | '?' | '*' | '[' | '\\')
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Command, String> {
        parse_from(Arguments::from_vec(args.iter().map(Into::into).collect()))
    }

    fn parse_cli(args: &[&str]) -> Cli {
        match parse_args(args).unwrap() {
            Command::Run(cli) => cli,
            other => panic!("expected run command, got {other:?}"),
        }
    }

    #[test]
    fn defaults_to_blobless_clone() {
        let cli = parse_cli(&["https://github.com/example/web-app"]);
        assert_eq!(cli.link, "https://github.com/example/web-app");
        assert_eq!(cli.clone_options, CloneOptions::default());
        assert!(cli.clone_options.blobless);
    }

    #[test]
    fn parses_full_clone_flag() {
        assert!(
            !parse_cli(&["https://github.com/example/web-app", "--full"])
                .clone_options
                .blobless
        );
        assert!(
            !parse_cli(&["--no-blobless", "https://github.com/example/web-app"])
                .clone_options
                .blobless
        );
    }

    #[test]
    fn parses_depth_and_branch_options_in_any_position() {
        let cli = parse_cli(&[
            "--depth=2",
            "https://github.com/example/web-app",
            "-b",
            "dev",
        ]);
        assert_eq!(cli.link, "https://github.com/example/web-app");
        assert_eq!(cli.clone_options.depth, Some(2));
        assert_eq!(cli.clone_options.branch.as_deref(), Some("dev"));

        let cli = parse_cli(&[
            "https://github.com/example/web-app",
            "--branch=feature/x",
            "--depth",
            "10",
        ]);
        assert_eq!(cli.clone_options.depth, Some(10));
        assert_eq!(cli.clone_options.branch.as_deref(), Some("feature/x"));
    }

    #[test]
    fn rejects_invalid_clone_options() {
        assert!(parse_args(&["https://github.com/example/web-app", "--depth", "0"]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--depth", "nope"]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--depth"]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--branch"]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--branch", ""]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--branch", "-x"]).is_err());
        for branch in [
            "feature..x",
            "feature x",
            "feature\\x",
            "feature/x.",
            "/feature",
            "feature/",
            "feature//x",
            "feature.lock",
            ".hidden",
            "bad:name",
            "bad?name",
            "bad*name",
            "@",
        ] {
            assert!(
                parse_args(&["https://github.com/example/web-app", "--branch", branch]).is_err(),
                "expected invalid branch {branch:?}"
            );
        }
    }

    #[test]
    fn treats_branch_value_as_value_not_command_flag() {
        assert!(parse_args(&["https://github.com/example/web-app", "--branch", "-h"]).is_err());
        assert!(parse_args(&["https://github.com/example/web-app", "--branch", "-u"]).is_err());
        assert!(
            parse_args(&["https://github.com/example/web-app", "--branch", "--config"]).is_err()
        );
    }

    #[test]
    fn preserves_help_and_config_commands() {
        assert_eq!(parse_args(&["--help"]).unwrap(), Command::Help);
        assert_eq!(parse_args(&["--version"]).unwrap(), Command::Version);
        assert_eq!(parse_args(&["--update"]).unwrap(), Command::Update);
        match parse_args(&["--config", "trust", "true"]).unwrap() {
            Command::Config(args) => {
                assert_eq!(args.variable, "trust");
                assert_eq!(args.value.as_deref(), Some("true"));
            }
            other => panic!("expected config command, got {other:?}"),
        }
    }
}
