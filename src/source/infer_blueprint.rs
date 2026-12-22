use crate::core::repo_ref::RepoRef;

// Currently stubbed; returns an error until blueprint inference is implemented.
pub fn infer_blueprint(_repo_ref: &RepoRef) -> Result<String, String> {
    Err("blueprint inference is not implemented yet".to_string())
}
