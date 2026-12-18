pub(super) fn render_command(template: &str, tool: &str) -> Vec<String> {
    template
        .replace("{tool}", tool)
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::render_command;

    #[test]
    fn renders_tool_into_command_template() {
        assert_eq!(
            render_command("{tool} install", "pnpm"),
            ["pnpm", "install"]
        );
        assert_eq!(
            render_command("{tool} install -g {tool}", "pnpm"),
            ["pnpm", "install", "-g", "pnpm"]
        );
    }
}
