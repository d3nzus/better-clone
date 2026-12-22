use std::process::Command;

use crate::app::config;
use crate::core::blueprint::validate_tool_name;
use crate::executor::command::render_command;
use crate::executor::verify::verify_dependencies;
use crate::source::supabase::install_syntax;

pub fn install_dependency(tool: &str, min_version: Option<&str>) -> Result<String, String> {
    validate_tool_name(tool)?;
    let platform = config::platform();
    let template = install_syntax(tool, &platform)
        .ok_or_else(|| format!("install syntax for {tool} on {platform} not found"))?;
    let parts = render_command(&template, tool);
    let Some((program, args)) = parts.split_first() else {
        return Err(format!("install syntax for {tool} on {platform} is empty"));
    };

    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|err| format!("failed to run install command for {tool}: {err}"))?;

    if !status.success() {
        return Err(format!("{tool} install failed with {status}"));
    }

    verify_dependencies(tool, min_version)
}
