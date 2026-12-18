use std::fs;

pub(super) fn copy_file(from: &str, to: &str) -> Result<String, String> {
    fs::copy(from, to).map_err(|err| format!("failed to copy {from} into {to}: {err}"))?;
    Ok(format!("Copied {from} into {to}"))
}
