use crate::core::repo_ref::RepoRef;
use crate::source::infer_blueprint::infer_blueprint;

/// Create a blueprint TOML string for a repository.
///
/// When inference is enabled, an inferred blueprint is used if one is
/// available. Otherwise this falls back to a minimal clone-only blueprint.
pub fn create_blueprint(repo_ref: &RepoRef, infer_enabled: bool) -> String {
    if infer_enabled {
        if let Ok(blueprint) = infer_blueprint(repo_ref) {
            if !blueprint.trim().is_empty() {
                return blueprint;
            }
        }
    }

    format!(
        "\
schema = 1
repo = \"github.com/{}\"

[[steps]]
type = \"clone\"
",
        repo_ref.slug()
    )
}
