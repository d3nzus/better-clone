// runs steps
mod clone;
mod verify;

use crate::blueprint::Step;
use crate::plan::Plan;
use clone::{clone_repo, clone_url};
pub use verify::verify_dependencies;

pub fn execute(plan: Plan) -> Result<(), String> {
    for step in &plan.steps {
        match step {
            Step::Clone => clone_repo(&clone_url(&plan.repo))?,
            Step::Verify => {
                for requirement in &plan.requirements {
                    verify_dependencies(&requirement.tool, requirement.min_version.as_deref())?;
                }
            }
            Step::Install { .. }
            | Step::CopyFile { .. }
            | Step::DockerBuild { .. }
            | Step::Run { .. } => {}
        }
    }

    Ok(())
}
