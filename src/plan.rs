// Blueprint -> Plan + preview text
use crate::blueprint::{Requirement, Step};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub repo: String,
    pub commit: Option<String>,
    pub requirements: Vec<Requirement>,
    pub steps: Vec<Step>,
}

impl Plan {
    pub fn generate_preview(&self) -> String {
        let mut preview = String::from("Blueprint loaded.\n\nbetter-clone will:\n");
        let visible_steps: Vec<String> = self
            .steps
            .iter()
            .filter_map(|step| self.describe_step(step))
            .collect();

        for (index, description) in visible_steps.iter().enumerate() {
            preview.push_str(&format!("    {}. {description}\n", index + 1));
        }

        if visible_steps.len() == 1 {
            preview.push_str(
                "\n
            Nothing else will run.
            ",
            )
        }
        preview
    }

    pub(crate) fn describe_step(&self, step: &Step) -> Option<String> {
        match step {
            Step::Clone => Some(match &self.commit {
                Some(commit) => format!("clone {} at {commit}", self.repo),
                None => format!("clone {}", self.repo),
            }),
            Step::Install { manager } => Some(format!("install dependencies with {manager}")),
            Step::Verify => {
                if self.requirements.is_empty() {
                    return None;
                }
                let dependencies = self
                    .requirements
                    .iter()
                    .map(|requirement| match &requirement.min_version {
                        Some(version) => format!("{} {version}", requirement.tool),
                        None => requirement.tool.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                Some(format!(
                    "verify dependencies and install if necessary ({dependencies})"
                ))
            }
            Step::CopyFile { from, to, .. } => Some(format!("copy {from} to {to}")),
            Step::DockerBuild { tag, .. } => Some(format!("build docker image {tag}")),
            Step::Run { command, .. } => Some(format!("run: {command}        [high risk]")),
        }
    }
}
