// Blueprint source trait
use crate::repo_ref::RepoRef;

pub mod blueprint_helper;
pub mod in_repo;
pub mod supabase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrieveResult {
    Found(String),
    NotFound,
    Err(String),
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    println!("Searching for blueprint for {}..", repo_ref.slug());

    let mut errors = Vec::new();

    for (name, result) in [
        ("in_repo", in_repo::retrieve_blueprint(repo_ref)),
        ("supabase", supabase::retrieve_blueprint(repo_ref)),
    ] {
        match result {
            RetrieveResult::Found(blueprint) => return RetrieveResult::Found(blueprint),
            RetrieveResult::NotFound => {}
            RetrieveResult::Err(err) => errors.push(format!("{name} error: {err}")),
        }
    }

    if !errors.is_empty() {
        return RetrieveResult::Err(errors.join("; "));
    }

    println!("No blueprint found. Loading default(clone only)");
    let blueprint = blueprint_helper::create_blueprint(repo_ref);
    // TODO: send the generated blueprint to supabase for storage.
    RetrieveResult::Found(blueprint)
}
