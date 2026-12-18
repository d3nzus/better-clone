use std::process::Command;

use crate::source::supabase::version_syntax;

pub fn verify_dependencies(tool: &str, min_version: Option<&str>) -> Result<(), String> {
    let syntax = version_syntax(tool).unwrap_or_else(|| "--version".to_string());
    let output = Command::new(tool)
        .arg(syntax)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .ok_or_else(|| match min_version {
            Some(version) => format!("{tool} {version} not found"),
            None => format!("{tool} not found"),
        })?;

    let Some(min_version) = min_version else {
        return Ok(());
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let output_text = if stdout.trim().is_empty() {
        stderr.into_owned()
    } else {
        stdout.into_owned()
    };

    let installed_version = output_text
        .split_whitespace()
        .find_map(parse_version)
        .ok_or_else(|| format!("{tool} not the right version"))?;
    let required_version =
        parse_version(min_version).ok_or_else(|| format!("{tool} not the right version"))?;

    if !version_at_least(&installed_version, &required_version) {
        return Err(format!("{tool} not the right version"));
    }

    Ok(())
}

fn parse_version(input: &str) -> Option<Vec<u64>> {
    let cleaned = input
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-' && c != '+')
        .trim_start_matches(['v', 'V']);
    let cleaned = cleaned.strip_prefix("go").unwrap_or(cleaned);
    let core = cleaned.split(['-', '+']).next()?;
    let mut parts = Vec::new();

    for part in core.split('.') {
        let part = part.split('_').next().unwrap_or(part);
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        parts.push(part.parse::<u64>().ok()?);
    }

    if parts.is_empty() || (parts.len() == 1 && cleaned.contains(['-', '+'])) {
        None
    } else {
        Some(parts)
    }
}

fn version_at_least(installed: &[u64], required: &[u64]) -> bool {
    let len = installed.len().max(required.len());
    for index in 0..len {
        let installed_part = installed.get(index).copied().unwrap_or(0);
        let required_part = required.get(index).copied().unwrap_or(0);
        if installed_part > required_part {
            return true;
        }
        if installed_part < required_part {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{parse_version, verify_dependencies, version_at_least};

    #[test]
    fn parses_and_compares_versions() {
        assert_eq!(parse_version("v1.2.3"), Some(vec![1, 2, 3]));
        assert_eq!(parse_version("1.2.3-rc1"), Some(vec![1, 2, 3]));
        assert_eq!(parse_version("go1.25.0"), Some(vec![1, 25, 0]));
        assert_eq!(parse_version("go1.25"), Some(vec![1, 25]));
        assert_eq!(parse_version("1.8.0_392"), Some(vec![1, 8, 0]));
        assert_eq!(parse_version("22"), Some(vec![22]));
        assert_eq!(parse_version("v22"), Some(vec![22]));
        assert_eq!(parse_version("version"), None);
        assert_eq!(parse_version("2026-11-05)"), None);
        assert_eq!(parse_version("3acc79c0c"), None);
        assert!(version_at_least(&[1, 2, 3], &[1, 2, 3]));
        assert!(version_at_least(&[2, 0, 0], &[1, 9, 9]));
        assert!(version_at_least(&[1, 2], &[1, 2, 0]));
        assert!(!version_at_least(&[1, 2, 3], &[1, 3, 0]));
    }

    #[test]
    fn verifies_installed_tool_and_reports_missing_or_outdated() {
        assert!(verify_dependencies("git", Some("0.0.1")).is_ok());
        assert!(verify_dependencies("cargo", Some("0.1.0")).is_ok());
        assert!(verify_dependencies("cargo", Some("1.100")).is_ok());
        assert!(verify_dependencies("node", Some("22")).is_ok());
        assert!(verify_dependencies("git", None).is_ok());
        assert_eq!(
            verify_dependencies("definitely-not-a-real-tool", Some("1.0.0")).unwrap_err(),
            "definitely-not-a-real-tool 1.0.0 not found"
        );
        assert_eq!(
            verify_dependencies("definitely-not-a-real-tool", None).unwrap_err(),
            "definitely-not-a-real-tool not found"
        );
        assert_eq!(
            verify_dependencies("git", Some("999.0.0")).unwrap_err(),
            "git not the right version"
        );
    }
}
