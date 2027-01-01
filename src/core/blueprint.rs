// Blueprint + Step types (serde)
use serde::Deserialize;

use crate::core::plan::Plan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneOptions {
    pub blobless: bool,
    pub depth: Option<u64>,
    pub branch: Option<String>,
}

impl Default for CloneOptions {
    fn default() -> Self {
        Self {
            blobless: true,
            depth: None,
            branch: None,
        }
    }
}

impl CloneOptions {
    pub fn describe(&self) -> Vec<String> {
        let mut details = vec![if self.blobless { "default" } else { "full" }.to_string()];
        if let Some(depth) = self.depth {
            details.push(format!("depth {depth}"));
        }
        if let Some(branch) = &self.branch {
            details.push(format!("branch {branch}"));
        }
        details
    }
}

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
    #[serde(default)]
    pub before_msg: Option<String>,
    #[serde(default)]
    pub after_msg: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Clone,
    Verify,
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
        if blueprint
            .steps
            .iter()
            .any(|step| matches!(step, Step::Verify))
        {
            return Err(
                "invalid blueprint: explicit `verify` step is not allowed; add tools to `requirements` instead"
                    .to_string(),
            );
        }
        Ok(blueprint)
    }

    pub fn into_plan(self) -> Plan {
        let mut steps = self.steps;
        if !self.requirements.is_empty() {
            steps.insert(0, Step::Verify);
        }
        let has_scheme = self.repo.contains("://") || self.repo.starts_with("git@");
        let clone_url = if has_scheme {
            self.repo.clone()
        } else {
            format!("https://{}", self.repo)
        };
        Plan {
            repo: self.repo,
            clone_url,
            clone_options: CloneOptions::default(),
            commit: self.commit,
            meta: self.meta,
            requirements: self.requirements,
            steps,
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
