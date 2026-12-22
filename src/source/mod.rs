// Blueprint source trait
use crate::app::config;
use crate::core::repo_ref::RepoRef;

pub mod create_blueprint;
pub mod in_repo;
pub mod infer_blueprint;
pub mod supabase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrieveResult {
    Found(String),
    NotFound,
    Untrustworthy,
    Err(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintOrigin {
    InRepo,
    Supabase,
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetrievedBlueprint {
    pub blueprint: String,
    pub origin: BlueprintOrigin,
    pub should_upload: bool,
}

pub fn retrieve_blueprint(repo_ref: &RepoRef) -> RetrieveResult {
    match retrieve_blueprint_with_origin(repo_ref) {
        Ok(retrieved) => RetrieveResult::Found(retrieved.blueprint),
        Err(err) => RetrieveResult::Err(err),
    }
}

pub fn retrieve_blueprint_with_origin(repo_ref: &RepoRef) -> Result<RetrievedBlueprint, String> {
    let mut errors = Vec::new();
    let mut has_untrustworthy_blueprint = false;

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
                return Ok(RetrievedBlueprint {
                    blueprint,
                    origin,
                    should_upload: false,
                });
            }
            RetrieveResult::NotFound => {}
            RetrieveResult::Untrustworthy => has_untrustworthy_blueprint = true,
            RetrieveResult::Err(err) => errors.push(format!("{name} error: {err}")),
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    let blueprint = create_blueprint::create_blueprint(repo_ref, config::infer());
    Ok(RetrievedBlueprint {
        blueprint,
        origin: BlueprintOrigin::Default,
        should_upload: !has_untrustworthy_blueprint,
    })
}

pub fn upload_default_blueprint(repo_ref: &RepoRef, blueprint_string: &str) -> Result<(), String> {
    supabase::upload_blueprint(repo_ref, blueprint_string)
}
