// Blueprint + Step types (serde)
use serde::Deserialize;

use crate::plan::Plan;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Blueprint {
    #[serde(default)]
    pub schema: Option<u32>,
    pub repo: String,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub requirements: Vec<Requirement>,
    #[serde(default)]
    pub meta: Meta,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Requirement {
    pub tool: String,
    #[serde(default)]
    pub min_version: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct Meta {
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Clone,
    Install,
    CopyFile {
        from: String,
        to: String,
    },
    DockerBuild {
        tag: String,
        #[serde(default)]
        optional: bool,
    },
    Run {
        command: String,
        #[serde(default)]
        optional: bool,
    },
}

impl Blueprint {
    pub fn parse(input: &str) -> Result<Self, String> {
        let blueprint: Self =
            toml::from_str(input).map_err(|err| format!("invalid blueprint: {err}"))?;
        for requirement in &blueprint.requirements {
            validate_tool_name(&requirement.tool)
                .map_err(|err| format!("invalid blueprint: {err}"))?;
        }
        Ok(blueprint)
    }

    pub fn into_plan(self) -> Plan {
        Plan {
            repo: self.repo,
            commit: self.commit,
            requirements: self.requirements,
            steps: self.steps,
        }
    }
}

pub fn parse(input: &str) -> Result<Plan, String> {
    Blueprint::parse(input).map(Blueprint::into_plan)
}

pub(crate) fn validate_tool_name(tool: &str) -> Result<(), String> {
    let valid = !tool.is_empty()
        && !tool.starts_with(['-', '.'])
        && tool.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | '+')
        });

    if !valid {
        return Err(format!(
            "invalid requirement tool `{tool}`: tool must be a command name, not a path"
        ));
    }

    Ok(())
}
