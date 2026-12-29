use better_clone::core::repo_ref::RepoRef;

fn parsed(input: &str) -> RepoRef {
    RepoRef::parse(input).unwrap_or_else(|err| panic!("expected {input:?} to parse: {err}"))
}

#[test]
fn parses_https_links() {
    for input in [
        "https://github.com/rust-lang/rust",
        "https://github.com/rust-lang/rust/",
        "https://github.com/rust-lang/rust.git",
        "https://github.com/rust-lang/rust.git/",
        "  https://github.com/rust-lang/rust  ",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.owner, "rust-lang");
        assert_eq!(repo.name, "rust");
        assert_eq!(repo.clone_url(), "https://github.com/rust-lang/rust.git");
    }
}

#[test]
fn parses_ssh_git_and_http_links() {
    for input in [
        "git@github.com:rust-lang/rust.git",
        "git@github.com:rust-lang/rust",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.slug(), "rust-lang/rust");
        assert_eq!(repo.web_url(), "https://github.com/rust-lang/rust");
        assert_eq!(repo.clone_url(), "git@github.com:rust-lang/rust.git");
    }

    for input in [
        "ssh://git@github.com/rust-lang/rust.git",
        "ssh://git@github.com/rust-lang/rust",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.slug(), "rust-lang/rust");
        assert_eq!(repo.web_url(), "https://github.com/rust-lang/rust");
        assert_eq!(repo.clone_url(), "ssh://git@github.com/rust-lang/rust.git");
    }

    for input in [
        "git://github.com/rust-lang/rust.git",
        "http://github.com/rust-lang/rust",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.slug(), "rust-lang/rust");
        assert_eq!(repo.web_url(), "https://github.com/rust-lang/rust");
        assert_eq!(
            repo.clone_url(),
            if input.starts_with("git://") {
                "git://github.com/rust-lang/rust.git"
            } else {
                "https://github.com/rust-lang/rust.git"
            }
        );
    }
}

#[test]
fn accepts_valid_name_characters() {
    let repo = parsed("https://github.com/some-user/some_repo.name-123");
    assert_eq!(repo.slug(), "some-user/some_repo.name-123");
}

#[test]
fn rejects_invalid_links() {
    for input in [
        "",
        "rust-lang/rust",
        "github.com/rust-lang/rust",
        "https://gitlab.com/rust-lang/rust",
        "https://github.com/rust-lang",
        "https://github.com/rust-lang/rust/extra",
        "https://github.com/rust-lang/rust/tree/main",
        "https://github.com/rust-lang/rust?tab=readme",
        "https://github.com/rust-lang/rust#readme",
        "https://github.com//rust",
        "https://github.com/rust-lang/",
        "https://github.com/rust-lang/.git",
        "https://github.com/-rust/rust",
        "https://github.com/rust-/rust",
        "https://github.com/rust--lang/rust",
        "https://github.com/rust-lang/..",
        "https://github.com/rust-lang/.",
        "https://github.com/rust-lang/rus t",
        "--upload-pack=evil",
        "-oProxyCommand=evil",
    ] {
        assert!(
            RepoRef::parse(input).is_err(),
            "expected {input:?} to be rejected"
        );
    }
}

#[test]
fn rejects_oversized_components() {
    let owner = "a".repeat(40);
    let repo = "a".repeat(101);
    assert!(RepoRef::parse(&format!("https://github.com/{owner}/repo")).is_err());
    assert!(RepoRef::parse(&format!("https://github.com/owner/{repo}")).is_err());
}
