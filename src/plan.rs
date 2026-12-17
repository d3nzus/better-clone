// Blueprint -> Plan + preview text
use crate::blueprint::Step;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub repo: String,
    pub commit: Option<String>,
    pub steps: Vec<Step>,
}

impl Plan {
    pub fn generate_preview(&self) -> String {
        let mut preview = String::from("Blueprint loaded.\n\nbetter-clone will:\n");

        for (index, step) in self.steps.iter().enumerate() {
            preview.push_str(&format!(
                "    {}. {}\n",
                index + 1,
                self.describe_step(step)
            ));
        }

        if self.steps.len() == 1 {
            preview.push_str(
                "\n
            Nothing else will run.
            ",
            )
        }
        preview
    }

    pub(crate) fn describe_step(&self, step: &Step) -> String {
        match step {
            Step::Clone => match &self.commit {
                Some(commit) => format!("clone {} at {commit}", self.repo),
                None => format!("clone {}", self.repo),
            },
            Step::Install { manager } => format!("install dependencies with {manager}"),
            Step::CopyFile { from, to, .. } => format!("copy {from} to {to}"),
            Step::DockerBuild { tag, .. } => format!("build docker image {tag}"),
            Step::Run { command, .. } => format!("run: {command}        [high risk]"),
        }
    }
}
