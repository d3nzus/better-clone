// runs steps
mod clone;
mod command;
mod copy_file;
mod install;
mod verify;

use crate::core::blueprint::{Requirement, Step};
use crate::core::plan::Plan;
use crate::frontend::ui;
use clone::clone_repo;
pub use clone::validate_branch;
use copy_file::copy_file;
pub use install::install_dependency;
pub use verify::verify_dependencies;

pub fn execute(plan: Plan) -> Result<(), String> {
    for step in &plan.steps {
        match step {
            Step::Clone => {
                let dir = clone_repo(&plan.clone_url, &plan.clone_options)?;
                std::env::set_current_dir(&dir)
                    .map_err(|err| format!("failed to enter cloned repository {dir}: {err}"))?;
            }
            Step::Verify => verify_requirements(&plan.requirements)?,
            Step::Install => {
                for requirement in &plan.requirements {
                    let status = ui::start_activity(&format!("Installing {}…", requirement.tool));
                    let message =
                        install_dependency(&requirement.tool, requirement.min_version.as_deref())?;
                    status.finish_with(&message);
                }
            }
            Step::CopyFile { from, to } => {
                let status = ui::start_activity(&format!("Copying {from} into {to}…"));
                let message = copy_file(from, to)?;
                status.finish_with(&message);
            }
            Step::DockerBuild { .. } | Step::Run { .. } => {}
        }
    }

    Ok(())
}

fn verify_requirements(requirements: &[Requirement]) -> Result<(), String> {
    for requirement in requirements {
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

    Ok(())
}
