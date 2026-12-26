use crate::core::repo_ref::RepoRef;
use crate::frontend::ui;
use crate::source::infer_blueprint::infer_blueprint;

/// Create a blueprint TOML string for a repository.
///
/// When inference is enabled, an inferred blueprint is used if one is
/// available. Otherwise this falls back to a minimal clone-only blueprint.
pub fn create_blueprint(repo_ref: &RepoRef, infer_enabled: bool) -> String {
    if infer_enabled {
        match infer_blueprint(repo_ref) {
            Ok(blueprint) if !blueprint.trim().is_empty() => return blueprint,
            Ok(_) => {}
            Err(err) => ui::print_warning(&format!("blueprint inference failed: {err}")),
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
