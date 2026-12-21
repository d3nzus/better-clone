use crate::core::repo_ref::RepoRef;

/// Create a blueprint TOML string for a repository.
pub fn create_blueprint(repo_ref: &RepoRef) -> String {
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
