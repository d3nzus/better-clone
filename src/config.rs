use std::env;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize, Serialize)]
struct Config {
    #[serde(default)]
    platform: Option<String>,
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

fn save(config: &Config) {
    let Some(path) = config_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let Ok(contents) = toml::to_string(config) else {
        return;
    };
    let _ = fs::write(path, contents);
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
    save(&config);
    detected
}
