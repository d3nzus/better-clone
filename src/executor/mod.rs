// runs steps
mod clone;
mod command;
mod install;
mod verify;

use crate::blueprint::Step;
use crate::plan::Plan;
use crate::ui;
use clone::{clone_repo, clone_url};
pub use install::install_dependency;
pub use verify::verify_dependencies;

pub fn execute(plan: Plan) -> Result<(), String> {
    for step in &plan.steps {
        match step {
            Step::Clone => clone_repo(&clone_url(&plan.repo))?,
            Step::Verify => {
                for requirement in &plan.requirements {
                    let tool = &requirement.tool;
                    let min_version = requirement.min_version.as_deref();
                    let status = ui::start_activity(&format!("Verifying {tool}…"));
                    match verify_dependencies(tool, min_version) {
                        Ok(message) => status.finish_with(&message),
                        Err(_) => {
                            status.clear();
                            let install_status = ui::start_activity(&format!("Installing {tool}…"));
                            let message = install_dependency(tool, min_version)?;
                            install_status.finish_with(&message);
                        }
                    }
                }
            }
            Step::Install => {
                for requirement in &plan.requirements {
                    let status = ui::start_activity(&format!("Installing {}…", requirement.tool));
                    let message =
                        install_dependency(&requirement.tool, requirement.min_version.as_deref())?;
                    status.finish_with(&message);
                }
            }
            Step::CopyFile { .. } | Step::DockerBuild { .. } | Step::Run { .. } => {}
        }
    }

    Ok(())
}
