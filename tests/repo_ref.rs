use postclone::core::repo_ref::{Provider, RepoRef};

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
fn parses_gitlab_and_nested_groups() {
    for input in [
        "https://gitlab.com/group/project",
        "https://gitlab.com/group/project.git",
        "git@gitlab.com:group/project.git",
        "ssh://git@gitlab.com/group/project.git",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.provider(), Provider::GitLab);
        assert_eq!(repo.host, "gitlab.com");
        assert_eq!(repo.slug(), "group/project");
        assert_eq!(repo.web_url(), "https://gitlab.com/group/project");
    }

    let nested = parsed("https://gitlab.com/group/subgroup/project");
    assert_eq!(nested.owner, "group/subgroup");
    assert_eq!(nested.name, "project");
    assert_eq!(nested.slug(), "group/subgroup/project");
    assert_eq!(
        nested.clone_url(),
        "https://gitlab.com/group/subgroup/project.git"
    );

    let ssh = parsed("git@gitlab.com:group/subgroup/project.git");
    assert_eq!(ssh.clone_url(), "git@gitlab.com:group/subgroup/project.git");

    let self_hosted = parsed("https://gitlab.example.com/team/project");
    assert_eq!(self_hosted.provider(), Provider::GitLab);
    assert_eq!(self_hosted.host, "gitlab.example.com");
    assert_eq!(
        self_hosted.web_url(),
        "https://gitlab.example.com/team/project"
    );
}

#[test]
fn parses_bitbucket_codeberg_and_self_hosted_hosts() {
    let bitbucket = parsed("https://bitbucket.org/workspace/repo.git");
    assert_eq!(bitbucket.provider(), Provider::Bitbucket);
    assert_eq!(bitbucket.slug(), "workspace/repo");
    assert_eq!(bitbucket.web_url(), "https://bitbucket.org/workspace/repo");
    assert_eq!(
        bitbucket.clone_url(),
        "https://bitbucket.org/workspace/repo.git"
    );

    let codeberg = parsed("git@codeberg.org:owner/repo.git");
    assert_eq!(codeberg.provider(), Provider::Codeberg);
    assert_eq!(codeberg.clone_url(), "git@codeberg.org:owner/repo.git");

    let forgejo = parsed("https://git.example.com/owner/repo");
    assert_eq!(forgejo.provider(), Provider::Generic);
    assert_eq!(forgejo.host, "git.example.com");
    assert_eq!(forgejo.web_url(), "https://git.example.com/owner/repo");
    assert_eq!(
        forgejo.clone_url(),
        "https://git.example.com/owner/repo.git"
    );

    let ssh = parsed("ssh://git@git.example.com/owner/repo.git");
    assert_eq!(ssh.clone_url(), "ssh://git@git.example.com/owner/repo.git");

    let with_port = parsed("https://git.example.com:3000/owner/repo");
    assert_eq!(with_port.port, Some(3000));
    assert_eq!(
        with_port.clone_url(),
        "https://git.example.com:3000/owner/repo.git"
    );
}

#[test]
fn parses_sourcehut_links() {
    for input in [
        "https://git.sr.ht/~user/repo",
        "https://sr.ht/~user/repo",
        "git@git.sr.ht:~user/repo",
        "ssh://git@git.sr.ht/~user/repo",
    ] {
        let repo = parsed(input);
        assert_eq!(repo.provider(), Provider::SourceHut);
        assert_eq!(repo.host, "git.sr.ht");
        assert_eq!(repo.owner, "~user");
        assert_eq!(repo.name, "repo");
        assert_eq!(repo.web_url(), "https://git.sr.ht/~user/repo");
    }

    assert_eq!(
        parsed("https://git.sr.ht/~user/repo").clone_url(),
        "https://git.sr.ht/~user/repo"
    );
    assert_eq!(
        parsed("git@git.sr.ht:~user/repo").clone_url(),
        "git@git.sr.ht:~user/repo"
    );
    assert_eq!(
        parsed("ssh://git@git.sr.ht/~user/repo").clone_url(),
        "ssh://git@git.sr.ht/~user/repo"
    );
}

#[test]
fn parses_azure_devops_links() {
    let https = parsed("https://dev.azure.com/org/project/_git/repo");
    assert_eq!(https.provider(), Provider::AzureDevOps);
    assert_eq!(https.owner, "org/project");
    assert_eq!(https.name, "repo");
    assert_eq!(
        https.web_url(),
        "https://dev.azure.com/org/project/_git/repo"
    );
    assert_eq!(
        https.clone_url(),
        "https://dev.azure.com/org/project/_git/repo"
    );

    let ssh = parsed("git@ssh.dev.azure.com:v3/org/project/repo");
    assert_eq!(ssh.provider(), Provider::AzureDevOps);
    assert_eq!(ssh.host, "dev.azure.com");
    assert_eq!(ssh.web_url(), "https://dev.azure.com/org/project/_git/repo");
    assert_eq!(ssh.clone_url(), "git@ssh.dev.azure.com:v3/org/project/repo");

    let ssh_url = parsed("ssh://git@ssh.dev.azure.com/v3/org/project/repo");
    assert_eq!(
        ssh_url.clone_url(),
        "ssh://git@ssh.dev.azure.com/v3/org/project/repo"
    );

    let legacy = parsed("https://org.visualstudio.com/project/_git/repo");
    assert_eq!(legacy.provider(), Provider::AzureDevOps);
    assert_eq!(legacy.host, "org.visualstudio.com");
    assert_eq!(legacy.owner, "org/project");
    assert_eq!(
        legacy.web_url(),
        "https://org.visualstudio.com/project/_git/repo"
    );
}

#[test]
fn builds_provider_aware_repo_ids() {
    assert_eq!(
        parsed("https://github.com/owner/repo").repo_id(),
        "github.com/owner/repo"
    );
    assert_eq!(
        parsed("https://gitlab.com/group/sub/repo").repo_id(),
        "gitlab.com/group/sub/repo"
    );
    assert_eq!(
        parsed("https://git.sr.ht/~user/repo").repo_id(),
        "git.sr.ht/~user/repo"
    );
    assert_eq!(
        parsed("https://dev.azure.com/org/project/_git/repo").repo_id(),
        "dev.azure.com/org/project/_git/repo"
    );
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
        "https://gitlab.com/group/repo/-/tree/main",
        "https://bitbucket.org/owner/repo/src/main",
        "https://codeberg.org/owner/repo/src/branch/main",
        "https://git.example.com/owner/repo/issues",
        "https://git.example.com/owner/repo/wiki",
        "https://git.example.com/owner/repo/src",
        "https://git.example.com/group/subgroup/repo",
        "https://git.sr.ht/user/repo",
        "https://git.sr.ht/~user",
        "https://dev.azure.com/org/project/repo",
        "git@ssh.dev.azure.com:org/project/repo",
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
