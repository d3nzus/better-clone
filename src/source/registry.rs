use crate::repo_ref::RepoRef;

use super::RetrieveResult;

pub fn retrieve_blueprint(_repo_ref: &RepoRef) -> RetrieveResult {
    RetrieveResult::NotFound
}
