use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::frontend::ui;

#[derive(Debug, Default, Deserialize, Serialize)]
struct Config {
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    trust: bool,
    #[serde(default)]
    infer: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    github_token: Option<String>,
}

impl Config {
    fn github_token(&self) -> Option<String> {
        self.github_token
            .as_deref()
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .map(str::to_string)
    }
}

fn config_path_for(app: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join(app).join("config.toml"))
    }

    #[cfg(target_os = "macos")]
    {
        env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(app)
                .join("config.toml")
        })
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join(app).join("config.toml"))
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = app;
        None
    }
}

fn config_path() -> Option<PathBuf> {
    config_path_for("postclone")
}

fn legacy_config_path() -> Option<PathBuf> {
    config_path_for("better-clone")
}

fn load_from_path(path: Option<&Path>) -> Option<Config> {
    let contents = fs::read_to_string(path?).ok()?;
    toml::from_str(&contents).ok()
}

fn load_from_paths(primary: Option<&Path>, legacy: Option<&Path>) -> Config {
    load_from_path(primary)
        .or_else(|| load_from_path(legacy))
        .unwrap_or_default()
}

fn load() -> Config {
    let primary = config_path();
    let legacy = legacy_config_path();
    load_from_paths(primary.as_deref(), legacy.as_deref())
}

fn save(config: &Config) -> Result<(), String> {
    let path = config_path().ok_or_else(|| "could not determine config directory".to_string())?;
    let parent = path
        .parent()
        .ok_or_else(|| format!("invalid config path: {}", path.display()))?;
    fs::create_dir_all(parent).map_err(|err| {
        format!(
            "failed to create config directory {}: {err}",
            parent.display()
        )
    })?;
    let contents =
        toml::to_string(config).map_err(|err| format!("failed to serialize config: {err}"))?;
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
            .map_err(|err| format!("failed to write {}: {err}", path.display()))?;
        file.write_all(contents.as_bytes())
            .map_err(|err| format!("failed to write {}: {err}", path.display()))?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
            .map_err(|err| format!("failed to set permissions on {}: {err}", path.display()))?;
    }
    #[cfg(not(unix))]
    {
        fs::write(&path, contents)
            .map_err(|err| format!("failed to write {}: {err}", path.display()))?;
    }
    Ok(())
}

pub fn platform() -> String {
    let mut config = load();
    if let Some(platform) = config
        .platform
        .as_deref()
        .map(str::trim)
        .filter(|platform| !platform.is_empty())
    {
        return platform.to_string();
    }

    let detected = env::consts::OS.to_string();
    config.platform = Some(detected.clone());
    let _ = save(&config);
    detected
}

pub fn trust() -> bool {
    load().trust
}

pub fn infer() -> bool {
    load().infer
}

pub fn github_token() -> Option<String> {
    load().github_token()
}

fn normalize_variable(variable: &str) -> Result<String, String> {
    let variable = variable.trim().to_ascii_lowercase();
    match variable.as_str() {
        "platform" | "trust" | "infer" | "github_token" => Ok(variable),
        _ => Err(format!(
            "unknown config variable: {variable} (expected one of: platform, trust, infer, github_token)"
        )),
    }
}

fn parse_token(value: &str) -> Result<Option<String>, String> {
    let token = value.trim();
    if matches!(token.to_ascii_lowercase().as_str(), "clear" | "unset") {
        return Ok(None);
    }
    if token.is_empty() {
        return Err("invalid value for github_token: token cannot be empty".to_string());
    }
    if token.chars().any(char::is_whitespace) {
        return Err(
            "invalid value for github_token: token must not contain whitespace".to_string(),
        );
    }
    Ok(Some(token.to_string()))
}

fn parse_bool(variable: &str, value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!(
            "invalid value for {variable}: {value} (expected true or false)"
        )),
    }
}

fn get_value(variable: &str) -> Result<(), String> {
    let variable = normalize_variable(variable)?;
    let config = load();
    let description = match variable.as_str() {
        "platform" => {
            "platform is checked on your first clone and is immutable to the user. It determines the behavior of certain steps."
        }
        "trust" => {
            "trust toggles trust mode. When turned on, postclone accepts unverified blueprints from registry."
        }
        "infer" => "infer toggles inference mode. Inference mode is an experimental feature.",
        "github_token" => {
            "github_token is a personal access token used for private GitHub lookups and HTTPS clones. Set it with `postclone --config github_token <token>` and clear it with `postclone --config github_token clear`."
        }
        _ => "invalid variable",
    };
    let value = match variable.as_str() {
        "platform" => config
            .platform
            .as_deref()
            .map(str::trim)
            .filter(|platform| !platform.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| env::consts::OS.to_string()),
        "trust" => config.trust.to_string(),
        "infer" => config.infer.to_string(),
        "github_token" => match config.github_token() {
            Some(_) => "configured".to_string(),
            None => "not set".to_string(),
        },
        _ => unreachable!(),
    };
    println!("{description}");
    println!("{} = {}", variable, value);
    Ok(())
}

fn set_value(variable: &str, value: &str) -> Result<(), String> {
    let msg = format!("Setting config variable: {variable}");
    let status = ui::start_activity(&msg);
    let variable = match normalize_variable(variable) {
        Ok(variable) => variable,
        Err(err) => {
            status.clear();
            return Err(err);
        }
    };
    let mut config = load();
    let stored = match variable.as_str() {
        "platform" => {
            status.clear();
            return Err("config variable is read-only: platform".to_string());
        }
        "trust" => match parse_bool(&variable, value) {
            Ok(value) => {
                config.trust = value;
                config.trust.to_string()
            }
            Err(err) => {
                status.clear();
                return Err(err);
            }
        },
        "infer" => match parse_bool(&variable, value) {
            Ok(value) => {
                config.infer = value;
                config.infer.to_string()
            }
            Err(err) => {
                status.clear();
                return Err(err);
            }
        },
        "github_token" => match parse_token(value) {
            Ok(token) => {
                let stored = if token.is_some() {
                    "configured".to_string()
                } else {
                    "not set".to_string()
                };
                config.github_token = token;
                stored
            }
            Err(err) => {
                status.clear();
                return Err(err);
            }
        },
        _ => unreachable!(),
    };
    if let Err(err) = save(&config) {
        status.clear();
        return Err(err);
    }
    status.finish_with(&format!("Config variable updated: {variable} = {stored}"));
    Ok(())
}

/// Display a config variable when `value` is empty, otherwise update it.
pub fn run(variable: &str, value: Option<&str>) -> Result<(), String> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => set_value(variable, value),
        None => get_value(variable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_github_token_variable() {
        assert_eq!(
            normalize_variable(" GitHub_Token ").unwrap(),
            "github_token"
        );
        assert!(normalize_variable("unknown").is_err());
    }

    #[test]
    fn parses_and_validates_tokens() {
        assert_eq!(
            parse_token("  ghp_example  ").unwrap(),
            Some("ghp_example".to_string())
        );
        assert_eq!(parse_token("clear").unwrap(), None);
        assert_eq!(parse_token("UNSET").unwrap(), None);
        assert!(parse_token("token with spaces").is_err());
        assert!(parse_token("token\nwith\nnewline").is_err());
    }

    #[test]
    fn reads_legacy_config_when_primary_is_missing() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "postclone-config-test-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let primary = dir.join("postclone.toml");
        let legacy = dir.join("better-clone.toml");
        fs::write(
            &legacy,
            "trust = true\ninfer = true\ngithub_token = \"legacy-token\"\n",
        )
        .unwrap();

        let config = load_from_paths(Some(&primary), Some(&legacy));
        assert!(config.trust);
        assert!(config.infer);
        assert_eq!(config.github_token(), Some("legacy-token".to_string()));

        fs::write(&primary, "trust = false\n").unwrap();
        let config = load_from_paths(Some(&primary), Some(&legacy));
        assert!(!config.trust);
        assert!(!config.infer);
        assert_eq!(config.github_token(), None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn masks_configured_token() {
        let config = Config {
            github_token: Some("secret-token".to_string()),
            ..Config::default()
        };
        assert_eq!(config.github_token(), Some("secret-token".to_string()));
        assert_eq!(
            Config {
                github_token: Some("  ".to_string()),
                ..Config::default()
            }
            .github_token(),
            None
        );
    }
}
