// Blueprint source trait
use crate::core::repo_ref::RepoRef;

pub mod default_blueprint;
pub mod in_repo;
pub mod supabase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrieveResult {
    Found(String),
    NotFound,
    Err(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintOrigin {
    InRepo,
    Supabase,
    Default,
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    retrieve_blueprint_with_origin(repo_ref).0
}

pub fn retrieve_blueprint_with_origin(
    repo_ref: &RepoRef,
) -> (RetrieveResult, Option<BlueprintOrigin>) {
    let mut errors = Vec::new();

    for (name, origin, result) in [
        (
            "in_repo",
            BlueprintOrigin::InRepo,
            in_repo::retrieve_blueprint(repo_ref),
        ),
        (
            "supabase",
            BlueprintOrigin::Supabase,
            supabase::retrieve_blueprint(repo_ref),
        ),
    ] {
        match result {
            RetrieveResult::Found(blueprint) => {
                return (RetrieveResult::Found(blueprint), Some(origin));
            }
            RetrieveResult::NotFound => {}
            RetrieveResult::Err(err) => errors.push(format!("{name} error: {err}")),
        }
    }

    if !errors.is_empty() {
        return (RetrieveResult::Err(errors.join("; ")), None);
    }

    let blueprint = default_blueprint::create_blueprint(repo_ref);
    // TODO: send the generated blueprint to supabase for storage.
    (
        RetrieveResult::Found(blueprint),
        Some(BlueprintOrigin::Default),
    )
}
