// Blueprint -> Plan + preview text
use crate::core::blueprint::CloneOptions;
use crate::core::blueprint::{Meta, Requirement, Step};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub repo: String,
    pub clone_url: String,
    pub clone_options: CloneOptions,
    pub commit: Option<String>,
    pub meta: Meta,
    pub requirements: Vec<Requirement>,
    pub steps: Vec<Step>,
}

impl Plan {
    pub fn generate_preview(&self) -> String {
        let mut preview = String::from("Blueprint loaded.\n\n");
        if let Some(description) = &self.meta.description {
            preview.push_str(&format!("{description}\n\n"));
        }
        if let Some(before_msg) = &self.meta.before_msg {
            preview.push_str(&format!("Note from blueprint author:\n{before_msg}\n\n"));
        }
        preview.push_str("postclone will:\n");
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
            Step::Clone => {
                let mut description = match &self.commit {
                    Some(commit) => format!("Clone {} at {commit}", self.repo),
                    None => format!("Clone {}", self.repo),
                };
                let details = self.clone_options.describe();
                if !details.is_empty() {
                    description.push_str(&format!(" ({})", details.join(", ")));
                }
                Some(description)
            }
            Step::Verify => self.describe_requirements(),
            Step::Install => Some("Install dependencies".to_string()),
            Step::CopyFile { from, to } => Some(format!("Copy {from} to {to}")),
            Step::DockerBuild { tag, .. } => Some(format!("Build docker image {tag}")),
            Step::Run { command, .. } => Some(format!("Run: {command}        [high risk]")),
        }
    }

    fn describe_requirements(&self) -> Option<String> {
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
            "Verify dependencies and install if necessary ({dependencies})"
        ))
    }
}
