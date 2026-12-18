// runs steps
mod clone;
mod command;
mod install;
mod verify;

use crate::blueprint::Step;
use crate::plan::Plan;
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
                    match verify_dependencies(tool, min_version) {
                        Ok(message) => println!("{message}"),
                        Err(_) => {
                            let message = install_dependency(tool, min_version)?;
                            println!("{message}");
                        }
                    }
                }
            }
            Step::Install => {
                for requirement in &plan.requirements {
                    let message =
                        install_dependency(&requirement.tool, requirement.min_version.as_deref())?;
                    println!("{message}");
                }
            }
            Step::CopyFile { .. } | Step::DockerBuild { .. } | Step::Run { .. } => {}
        }
    }

    Ok(())
}
