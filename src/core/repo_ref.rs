// parse and validate the link
use std::fmt;

const GITHUB: &str = "github.com";
const MAX_OWNER_LEN: usize = 39; // from github's name limits
const MAX_REPO_LEN: usize = 100; // from github's repo name limits

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneProtocol {
    Https,
    SshScp,
    SshUrl,
    Git,
}

// we split the owner and name and combine them again later for security purposes. we dont wanna run raw inputs into
// the user's bash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRef {
    pub owner: String,
    pub name: String,
    pub protocol: CloneProtocol,
}

impl RepoRef {
    pub fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();
        let (path, protocol) = strip_github_prefix(input).ok_or_else(|| {
            "expected a GitHub link like https://github.com/<owner>/<repo> or \
             git@github.com:<owner>/<repo>.git"
                .to_string()
        })?;

        let path = path.strip_suffix('/').unwrap_or(path);
        let (owner, name) = path
            .split_once('/')
            .ok_or_else(|| "GitHub link must include both <owner> and <repo>".to_string())?;

        if name.contains('/') {
            return Err("GitHub link must point to the repository root".to_string());
        }

        let name = name.strip_suffix(".git").unwrap_or(name);

        if !is_valid_owner(owner) {
            return Err(format!("invalid GitHub owner: {owner:?}"));
        }
        if !is_valid_repo_name(name) {
            return Err(format!("invalid GitHub repository name: {name:?}"));
        }

        Ok(Self {
            owner: owner.to_string(),
            name: name.to_string(),
            protocol,
        })
    }

    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    pub fn web_url(&self) -> String {
        format!("https://{GITHUB}/{}", self.slug())
    }

    pub fn clone_url(&self) -> String {
        match self.protocol {
            CloneProtocol::Https => format!("https://{GITHUB}/{}.git", self.slug()),
            CloneProtocol::SshScp => format!("git@{GITHUB}:{}.git", self.slug()),
            CloneProtocol::SshUrl => format!("ssh://git@{GITHUB}/{}.git", self.slug()),
            CloneProtocol::Git => format!("git://{GITHUB}/{}.git", self.slug()),
        }
    }
}

impl fmt::Display for RepoRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.web_url())
    }
}

fn strip_github_prefix(input: &str) -> Option<(&str, CloneProtocol)> {
    for (prefix, protocol) in [
        ("https://github.com/", CloneProtocol::Https),
        ("http://github.com/", CloneProtocol::Https),
        ("git@github.com:", CloneProtocol::SshScp),
        ("ssh://git@github.com/", CloneProtocol::SshUrl),
        ("git://github.com/", CloneProtocol::Git),
    ] {
        if let Some(path) = input.strip_prefix(prefix) {
            return Some((path, protocol));
        }
    }
    None
}

fn is_valid_owner(owner: &str) -> bool {
    let bytes = owner.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_OWNER_LEN
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        && !owner.contains("--")
}

fn is_valid_repo_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_REPO_LEN
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        && name != "."
        && name != ".."
}
