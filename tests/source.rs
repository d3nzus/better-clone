use postclone::core::blueprint::{self, Step};
use postclone::core::repo_ref::RepoRef;
use postclone::source::create_blueprint;
use postclone::source::{self, RetrieveResult};

#[test]
fn creates_blueprint_text_for_repo() {
    let repo = RepoRef::parse("https://github.com/example/web-app.git").unwrap();
    let blueprint = create_blueprint::create_blueprint(&repo, false);
    assert_eq!(
        blueprint,
        "\
schema = 1
repo = \"github.com/example/web-app\"

[[steps]]
type = \"clone\"
"
    );
}

#[test]
fn creates_blueprint_text_for_non_github_repo() {
    let repo = RepoRef::parse("https://gitlab.com/group/subgroup/web-app.git").unwrap();
    let blueprint = create_blueprint::create_blueprint(&repo, false);
    assert_eq!(
        blueprint,
        "\
schema = 1
repo = \"gitlab.com/group/subgroup/web-app\"

[[steps]]
type = \"clone\"
"
    );
    let plan = blueprint::parse(&blueprint).unwrap();
    assert_eq!(plan.clone_url, "https://gitlab.com/group/subgroup/web-app");
}

#[test]
fn infer_mode_falls_back_to_default_blueprint() {
    let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();
    let blueprint = create_blueprint::create_blueprint(&repo, true);
    assert!(blueprint.contains("repo = \"github.com/example/web-app\""));
    assert!(blueprint.contains("type = \"clone\""));
}

#[test]
fn creates_parseable_blueprint_when_not_found() {
    let repo = RepoRef::parse("https://github.com/example/web-app").unwrap();

    let blueprint_text = match source::retrieve_blueprint(&repo) {
        RetrieveResult::Found(text) => text,
        other => panic!("expected generated blueprint, got {other:?}"),
    };

    assert!(blueprint_text.contains("schema = 1"));
    assert!(blueprint_text.contains("repo = \"github.com/example/web-app\""));
    assert!(blueprint_text.contains("type = \"clone\""));

    let plan = blueprint::parse(&blueprint_text).unwrap();
    assert_eq!(plan.repo, "github.com/example/web-app");
    assert_eq!(plan.commit, None);
    assert_eq!(plan.steps, vec![Step::Clone]);
}
