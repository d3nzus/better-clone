use std::fs;
use std::io::Write;
use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;
use std::process::ExitCode;

const REPO: &str = "d3nzus/better-clone";

fn asset_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("better-clone-linux-x86_64"),
        ("windows", "x86_64") => Some("better-clone-windows-x86_64.exe"),
        _ => None,
    }
}

fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let version = version.trim().trim_start_matches('v');
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn is_newer(remote: &str, current: &str) -> bool {
    match (parse_version(remote), parse_version(current)) {
        (Some(remote), Some(current)) => remote > current,
        _ => false,
    }
}

/// Returns the latest version when the running binary is outdated.
pub fn check_for_update() -> Option<String> {
    let current = env!("CARGO_PKG_VERSION");
    let latest = crate::source::supabase::latest_version()?;
    if !is_newer(&latest, current) {
        return None;
    }
    Some(latest)
}

#[cfg(windows)]
fn old_binary_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

/// Best-effort cleanup of the previous binary left behind by a Windows self-update.
pub fn cleanup_old_binary() {
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(old_binary_path(&exe));
    }
}

pub fn run_update() -> ExitCode {
    let current = env!("CARGO_PKG_VERSION");
    let check_status = crate::frontend::ui::start_activity("Checking for updates…");
    let Some(latest) = crate::source::supabase::latest_version() else {
        check_status.clear();
        eprintln!("error: could not check the latest version");
        return ExitCode::from(1);
    };
    check_status.finish_with("Checked for updates");
    if !is_newer(&latest, current) {
        crate::frontend::ui::print_status(&format!("Already up to date ({current})"));
        return ExitCode::SUCCESS;
    }

    let Some(asset) = asset_name() else {
        eprintln!(
            "error: no release available for {}/{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        return ExitCode::from(1);
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            eprintln!("error: could not locate current executable: {err}");
            return ExitCode::from(1);
        }
    };
    let Some(dir) = exe.parent() else {
        eprintln!("error: could not locate executable directory");
        return ExitCode::from(1);
    };

    let tag = if latest.starts_with('v') {
        latest.clone()
    } else {
        format!("v{latest}")
    };
    let url = format!("https://github.com/{REPO}/releases/download/{tag}/{asset}");
    let tmp = dir.join(format!(".download-{asset}"));
    let download_status = crate::frontend::ui::start_activity(&format!("Downloading {latest}…"));
    let response = match ureq::get(&url).call() {
        Ok(response) => response,
        Err(err) => {
            download_status.clear();
            eprintln!("error: failed to download {url}: {err}");
            return ExitCode::from(1);
        }
    };
    let mut file = match fs::File::create(&tmp) {
        Ok(file) => file,
        Err(err) => {
            download_status.clear();
            eprintln!("error: failed to create {}: {err}", tmp.display());
            return ExitCode::from(1);
        }
    };
    if let Err(err) =
        std::io::copy(&mut response.into_reader(), &mut file).and_then(|_| file.flush())
    {
        download_status.clear();
        let _ = fs::remove_file(&tmp);
        eprintln!("error: failed to save update: {err}");
        return ExitCode::from(1);
    }
    drop(file);
    download_status.finish_with(&format!("Downloaded {latest}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(err) = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)) {
            let _ = fs::remove_file(&tmp);
            eprintln!("error: failed to make update executable: {err}");
            return ExitCode::from(1);
        }
    }

    let verify_status = crate::frontend::ui::start_activity("Verifying downloaded binary…");
    if let Err(err) = verify_downloaded_version(&tmp, &latest) {
        verify_status.clear();
        let _ = fs::remove_file(&tmp);
        eprintln!("error: {err}");
        return ExitCode::from(1);
    }
    verify_status.finish_with("Verified downloaded binary");

    if let Err(err) = replace_binary(&exe, &tmp) {
        let _ = fs::remove_file(&tmp);
        eprintln!("error: failed to replace {}: {err}", exe.display());
        return ExitCode::from(1);
    }

    crate::frontend::ui::print_status(&format!("Updated to {latest}"));
    ExitCode::SUCCESS
}

fn verify_downloaded_version(path: &Path, expected: &str) -> Result<(), String> {
    let output = std::process::Command::new(path)
        .arg("--version")
        .output()
        .map_err(|err| format!("failed to run downloaded binary: {err}"))?;
    let reported = String::from_utf8_lossy(&output.stdout);
    let reported_version = reported.split_whitespace().nth(1).unwrap_or("");
    if parse_version(reported_version) != parse_version(expected) {
        return Err(format!(
            "downloaded binary reports version {}, expected {}",
            if reported_version.is_empty() {
                "unknown"
            } else {
                reported_version
            },
            expected
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn replace_binary(exe: &Path, tmp: &Path) -> std::io::Result<()> {
    fs::rename(tmp, exe)
}

#[cfg(windows)]
fn replace_binary(exe: &Path, tmp: &Path) -> std::io::Result<()> {
    let old = old_binary_path(exe);
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old)?;
    if let Err(err) = fs::rename(tmp, exe) {
        let _ = fs::rename(&old, exe);
        return Err(err);
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn replace_binary(_exe: &Path, _tmp: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "self-update is not supported on this platform",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("v0.1.1", "0.1.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
        assert!(!is_newer("invalid", "0.1.0"));
    }

    #[test]
    fn parses_versions() {
        assert_eq!(parse_version("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_version("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
    }
}
