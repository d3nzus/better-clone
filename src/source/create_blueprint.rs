use crate::app::config::infer;
use crate::core::repo_ref::RepoRef;
use crate::source::infer_blueprint::infer_blueprint;

/// Create a blueprint TOML string for a repository.
pub fn create_blueprint(repo_ref: &RepoRef) -> String {
    match infer() {
        true => infer_blueprint(),
        false => format!(
            "\
schema = 1
repo = \"github.com/{}\"

[[steps]]
type = \"clone\"
",
            repo_ref.slug()
        ),
    }
}
