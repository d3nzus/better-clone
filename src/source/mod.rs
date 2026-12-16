// Blueprint source trait
use crate::repo_ref::RepoRef;

pub mod blueprint_helper;
pub mod cache;
pub mod registry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrieveResult {
    Found(String),
    NotFound,
    Err(String),
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    println!("Searching for blueprint for {}..", repo_ref.slug());
    let cache_result = cache::retrieve_blueprint(repo_ref);
    let cache_err = match cache_result {
        RetrieveResult::Found(blueprint) => return RetrieveResult::Found(blueprint),
        RetrieveResult::NotFound => None,
        RetrieveResult::Err(err) => Some(err),
    };

    let registry_result = registry::retrieve_blueprint(repo_ref);

    match (cache_err, registry_result) {
        (_, RetrieveResult::Found(blueprint)) => RetrieveResult::Found(blueprint),
        (None, RetrieveResult::NotFound) => {
            println!("No blueprint found. Loading default(clone only)");
            let blueprint = blueprint_helper::create_blueprint(repo_ref);
            // TODO: send the generated blueprint to the registry for storage.
            RetrieveResult::Found(blueprint)
        }
        (Some(cache_err), RetrieveResult::NotFound) => RetrieveResult::Err(format!(
            "cache error: {cache_err}; registry: blueprint not found"
        )),
        (None, RetrieveResult::Err(registry_err)) => RetrieveResult::Err(format!(
            "cache: blueprint not found; registry error: {registry_err}"
        )),
        (Some(cache_err), RetrieveResult::Err(registry_err)) => RetrieveResult::Err(format!(
            "cache error: {cache_err}; registry error: {registry_err}"
        )),
    }
}
