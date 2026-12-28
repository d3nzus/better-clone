use std::env;
use std::fs;
use std::path::PathBuf;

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
}

fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("APPDATA")
            .map(|dir| PathBuf::from(dir).join("better-clone").join("config.toml"))
    }

    #[cfg(target_os = "macos")]
    {
        env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("better-clone")
                .join("config.toml")
        })
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join("better-clone").join("config.toml"))
    }

    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

fn load() -> Config {
    let Some(path) = config_path() else {
        return Config::default();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return Config::default();
    };
    toml::from_str(&contents).unwrap_or_default()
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
    fs::write(&path, contents)
        .map_err(|err| format!("failed to write {}: {err}", path.display()))?;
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

fn normalize_variable(variable: &str) -> Result<String, String> {
    let variable = variable.trim().to_ascii_lowercase();
    match variable.as_str() {
        "platform" | "trust" | "infer" => Ok(variable),
        _ => Err(format!(
            "unknown config variable: {variable} (expected one of: platform, trust, infer)"
        )),
    }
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
            "trust toggles trust mode. When turned on, better-clone accepts unverified blueprints from registry."
        }
        "infer" => "infer toggles inference mode. Inference mode is an experimental feature.",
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
