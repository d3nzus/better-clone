// parse and validate the link
use std::fmt;

const MAX_GITHUB_OWNER_LEN: usize = 39; // from github's name limits
const MAX_GITHUB_REPO_LEN: usize = 100; // from github's repo name limits
const MAX_GENERIC_SEGMENT_LEN: usize = 255;
const MAX_HOST_LEN: usize = 253;
const MAX_HOST_LABEL_LEN: usize = 63;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneProtocol {
    Https,
    SshScp,
    SshUrl,
    Git,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    GitHub,
    GitLab,
    Bitbucket,
    Codeberg,
    SourceHut,
    AzureDevOps,
    Generic, // Self-hosted Gitea, Forgejo, GitLab, or another Git host using the standard `owner/repo` URL layout.
}

// we split the owner and name and combine them again later for security purposes. we dont wanna run raw inputs into
// the user's bash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoRef {
    pub host: String,
    pub port: Option<u16>,
    pub owner: String,
    pub name: String,
    pub protocol: CloneProtocol,
    provider: Provider,
}

struct ParsedPath {
    owner: String,
    name: String,
}

struct SplitLink<'a> {
    hostname: String,
    port: Option<u16>,
    path: &'a str,
    protocol: CloneProtocol,
}

impl RepoRef {
    pub fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();
        if input.is_empty() {
            return Err(expected_link_error());
        }

        let split = split_input(input)?;
        let detected = detect_provider(&split.hostname);
        let (provider, host) = match detected {
            Provider::SourceHut => (Provider::SourceHut, "git.sr.ht".to_string()),
            Provider::AzureDevOps if split.hostname == "ssh.dev.azure.com" => {
                (Provider::AzureDevOps, "dev.azure.com".to_string())
            }
            _ => (detected, split.hostname.clone()),
        };

        let parsed = match provider {
            Provider::AzureDevOps => parse_azure_path(&split.hostname, split.path)?,
            Provider::SourceHut => parse_sourcehut_path(split.path)?,
            _ => parse_standard_path(provider, &split.hostname, split.path)?,
        };

        Ok(Self {
            host,
            port: split.port,
            owner: parsed.owner,
            name: parsed.name,
            protocol: split.protocol,
            provider,
        })
    }

    pub fn provider(&self) -> Provider {
        self.provider
    }

    /// Host including an explicit non-default port, if one was supplied.
    pub fn authority(&self) -> String {
        match self.port {
            Some(port) => format!("{}:{port}", self.host),
            None => self.host.clone(),
        }
    }

    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    /// The repository path as it appears on the provider's web UI.
    pub fn web_path(&self) -> String {
        match self.provider {
            Provider::AzureDevOps if self.host.ends_with(".visualstudio.com") => {
                let project = self
                    .owner
                    .split_once('/')
                    .map(|(_, project)| project)
                    .unwrap_or(&self.owner);
                format!("{project}/_git/{}", self.name)
            }
            Provider::AzureDevOps => format!("{}/_git/{}", self.owner, self.name),
            _ => self.slug(),
        }
    }

    /// Host plus web path, as used in blueprints (for example
    /// `github.com/owner/repo` or `dev.azure.com/org/project/_git/repo`).
    pub fn repo_id(&self) -> String {
        format!("{}/{}", self.authority(), self.web_path())
    }

    pub fn web_url(&self) -> String {
        format!("https://{}/{}", self.authority(), self.web_path())
    }

    pub fn clone_url(&self) -> String {
        match self.provider {
            Provider::SourceHut => match self.protocol {
                CloneProtocol::Https => format!("https://{}/{}", self.authority(), self.slug()),
                CloneProtocol::SshScp => format!("git@{}:{}", self.host, self.slug()),
                CloneProtocol::SshUrl => format!("ssh://git@{}/{}", self.authority(), self.slug()),
                CloneProtocol::Git => format!("git://{}/{}", self.authority(), self.slug()),
            },
            Provider::AzureDevOps => {
                let (org, project) = self
                    .owner
                    .split_once('/')
                    .unwrap_or((self.owner.as_str(), ""));
                match self.protocol {
                    CloneProtocol::Https => {
                        format!("https://{}/{}", self.authority(), self.web_path())
                    }
                    CloneProtocol::SshScp => {
                        format!("git@ssh.dev.azure.com:v3/{org}/{project}/{}", self.name)
                    }
                    CloneProtocol::SshUrl => {
                        format!(
                            "ssh://git@ssh.dev.azure.com/v3/{org}/{project}/{}",
                            self.name
                        )
                    }
                    CloneProtocol::Git => {
                        format!("git://{}/{}", self.authority(), self.web_path())
                    }
                }
            }
            _ => match self.protocol {
                CloneProtocol::Https => {
                    format!("https://{}/{}.git", self.authority(), self.slug())
                }
                CloneProtocol::SshScp => format!("git@{}:{}.git", self.host, self.slug()),
                CloneProtocol::SshUrl => {
                    format!("ssh://git@{}/{}.git", self.authority(), self.slug())
                }
                CloneProtocol::Git => format!("git://{}/{}.git", self.authority(), self.slug()),
            },
        }
    }
}

impl fmt::Display for RepoRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.web_url())
    }
}

fn expected_link_error() -> String {
    "expected a repository link like https://github.com/<owner>/<repo> or \
     git@github.com:<owner>/<repo>.git"
        .to_string()
}

fn split_input(input: &str) -> Result<SplitLink<'_>, String> {
    for (prefix, protocol) in [
        ("https://", CloneProtocol::Https),
        ("http://", CloneProtocol::Https),
        ("ssh://", CloneProtocol::SshUrl),
        ("git://", CloneProtocol::Git),
    ] {
        if let Some(rest) = input.strip_prefix(prefix) {
            return split_url(rest, protocol);
        }
    }

    if let Some(rest) = input.strip_prefix("git@") {
        let (authority, path) = rest.split_once(':').ok_or_else(expected_link_error)?;
        if authority.contains('/') || authority.contains('@') {
            return Err(expected_link_error());
        }
        let (hostname, port) = parse_authority(authority)?;
        return Ok(SplitLink {
            hostname,
            port,
            path,
            protocol: CloneProtocol::SshScp,
        });
    }

    Err(expected_link_error())
}

fn split_url<'a>(rest: &'a str, protocol: CloneProtocol) -> Result<SplitLink<'a>, String> {
    let (authority, path) = rest.split_once('/').ok_or_else(expected_link_error)?;
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    if authority.is_empty() || path.is_empty() {
        return Err(expected_link_error());
    }
    let (hostname, port) = parse_authority(authority)?;
    Ok(SplitLink {
        hostname,
        port,
        path,
        protocol,
    })
}

fn parse_authority(authority: &str) -> Result<(String, Option<u16>), String> {
    if authority.is_empty() {
        return Err("repository link is missing a host".to_string());
    }

    let (host_part, port) = if let Some((host, port_text)) = authority.rsplit_once(':') {
        if port_text.is_empty() || !port_text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(format!("invalid port in repository host: {authority:?}"));
        }
        let port: u16 = port_text
            .parse()
            .map_err(|_| format!("invalid port in repository host: {authority:?}"))?;
        if port == 0 {
            return Err(format!("invalid port in repository host: {authority:?}"));
        }
        (host, Some(port))
    } else {
        (authority, None)
    };

    let host = host_part.to_ascii_lowercase();
    if host.is_empty()
        || host.len() > MAX_HOST_LEN
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || !host.split('.').all(is_valid_host_label)
    {
        return Err(format!("invalid repository host: {host_part:?}"));
    }

    Ok((host, port))
}

fn is_valid_host_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_HOST_LABEL_LEN
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn detect_provider(host: &str) -> Provider {
    match host {
        "github.com" => Provider::GitHub,
        "gitlab.com" => Provider::GitLab,
        "bitbucket.org" => Provider::Bitbucket,
        "codeberg.org" => Provider::Codeberg,
        "git.sr.ht" | "sr.ht" => Provider::SourceHut,
        "dev.azure.com" | "ssh.dev.azure.com" => Provider::AzureDevOps,
        _ if host.ends_with(".visualstudio.com") => Provider::AzureDevOps,
        _ if host.split('.').any(|label| label == "gitlab") => Provider::GitLab,
        _ => Provider::Generic,
    }
}

fn parse_standard_path(
    provider: Provider,
    host: &str,
    raw_path: &str,
) -> Result<ParsedPath, String> {
    let path = clean_path(raw_path)?;
    let segments = split_segments(path)?;
    let label = provider_label(provider, host);

    match provider {
        Provider::GitHub | Provider::Bitbucket | Provider::Codeberg => {
            if segments.len() < 2 {
                return Err(format!("{label} link must include both <owner> and <repo>"));
            }
            if segments.len() > 2 {
                return Err(format!("{label} link must point to the repository root"));
            }
        }
        Provider::GitLab => {
            if segments.len() < 2 {
                return Err(format!("{label} link must include both <owner> and <repo>"));
            }
            if segments.contains(&"-") {
                return Err(format!("{label} link must point to the repository root"));
            }
        }
        Provider::Generic => {
            if segments.len() < 2 {
                return Err(format!("{label} link must include both <owner> and <repo>"));
            }
            if segments.len() > 2
                && segments[2..segments.len() - 1]
                    .iter()
                    .any(|segment| is_web_subpath_segment(segment))
            {
                return Err(format!("{label} link must point to the repository root"));
            }
        }
        Provider::SourceHut | Provider::AzureDevOps => unreachable!(),
    }

    let name = segments[segments.len() - 1];
    let name = name.strip_suffix(".git").unwrap_or(name);
    let owner_segments = &segments[..segments.len() - 1];

    if provider == Provider::GitHub {
        if owner_segments.len() != 1 || !is_valid_github_owner(owner_segments[0]) {
            return Err(format!(
                "invalid GitHub owner: {:?}",
                owner_segments.join("/")
            ));
        }
        if !is_valid_github_repo_name(name) {
            return Err(format!("invalid GitHub repository name: {name:?}"));
        }
    } else {
        let owner = owner_segments.join("/");
        if !owner_segments
            .iter()
            .all(|segment| is_valid_namespace_segment(segment))
        {
            return Err(format!("invalid {label} owner: {owner:?}"));
        }
        if !is_valid_repo_name(name, MAX_GENERIC_SEGMENT_LEN) {
            return Err(format!("invalid {label} repository name: {name:?}"));
        }
    }

    Ok(ParsedPath {
        owner: owner_segments.join("/"),
        name: name.to_string(),
    })
}

fn parse_sourcehut_path(raw_path: &str) -> Result<ParsedPath, String> {
    let path = clean_path(raw_path)?;
    let segments = split_segments(path)?;
    if segments.len() != 2 {
        return Err(
            "SourceHut link must point to a repository like https://git.sr.ht/~user/<repo>"
                .to_string(),
        );
    }

    let owner = segments[0];
    let user = owner
        .strip_prefix('~')
        .ok_or_else(|| "invalid SourceHut owner: expected a leading `~`".to_string())?;
    if !is_valid_sourcehut_user(user) {
        return Err(format!("invalid SourceHut owner: {owner:?}"));
    }

    let name = segments[1];
    let name = name.strip_suffix(".git").unwrap_or(name);
    if !is_valid_repo_name(name, MAX_GENERIC_SEGMENT_LEN) {
        return Err(format!("invalid SourceHut repository name: {name:?}"));
    }

    Ok(ParsedPath {
        owner: owner.to_string(),
        name: name.to_string(),
    })
}

fn parse_azure_path(original_host: &str, raw_path: &str) -> Result<ParsedPath, String> {
    let path = clean_path(raw_path)?;
    let segments = split_segments(path)?;

    let (org, project, repo_name) = if original_host == "ssh.dev.azure.com"
        || segments.first() == Some(&"v3")
    {
        if original_host != "ssh.dev.azure.com" || segments.len() != 4 || segments[0] != "v3" {
            return Err(
                "Azure DevOps SSH link must look like git@ssh.dev.azure.com:v3/<org>/<project>/<repo>"
                    .to_string(),
            );
        }
        (segments[1], segments[2], segments[3])
    } else if let Some(org) = original_host.strip_suffix(".visualstudio.com") {
        let repo_segments = if segments.len() == 4 && segments[0] == "DefaultCollection" {
            &segments[1..]
        } else {
            &segments[..]
        };
        if repo_segments.len() != 3 || repo_segments[1] != "_git" {
            return Err(
                "Azure DevOps link must look like https://<org>.visualstudio.com/<project>/_git/<repo>"
                    .to_string(),
            );
        }
        (org, repo_segments[0], repo_segments[2])
    } else {
        if segments.len() != 4 || segments[2] != "_git" {
            return Err(
                "Azure DevOps link must look like https://dev.azure.com/<org>/<project>/_git/<repo>"
                    .to_string(),
            );
        }
        (segments[0], segments[1], segments[3])
    };

    if !is_valid_namespace_segment(org) {
        return Err(format!("invalid Azure DevOps organization: {org:?}"));
    }
    if !is_valid_namespace_segment(project) {
        return Err(format!("invalid Azure DevOps project: {project:?}"));
    }
    let repo_name = repo_name.strip_suffix(".git").unwrap_or(repo_name);
    if !is_valid_repo_name(repo_name, MAX_GENERIC_SEGMENT_LEN) {
        return Err(format!(
            "invalid Azure DevOps repository name: {repo_name:?}"
        ));
    }

    Ok(ParsedPath {
        owner: format!("{org}/{project}"),
        name: repo_name.to_string(),
    })
}

fn provider_label(provider: Provider, host: &str) -> String {
    match provider {
        Provider::GitHub => "GitHub".to_string(),
        Provider::GitLab => "GitLab".to_string(),
        Provider::Bitbucket => "Bitbucket".to_string(),
        Provider::Codeberg => "Codeberg".to_string(),
        Provider::SourceHut => "SourceHut".to_string(),
        Provider::AzureDevOps => "Azure DevOps".to_string(),
        Provider::Generic => host.to_string(),
    }
}

fn clean_path(raw_path: &str) -> Result<&str, String> {
    if raw_path.is_empty() {
        return Err("repository link is missing a repository path".to_string());
    }
    if raw_path
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
        || raw_path.contains(['?', '#', '\\'])
    {
        return Err(
            "repository link must not include whitespace, queries, or fragments".to_string(),
        );
    }
    let path = raw_path.strip_suffix('/').unwrap_or(raw_path);
    if path.is_empty() {
        return Err("repository link is missing a repository path".to_string());
    }
    Ok(path)
}

fn split_segments(path: &str) -> Result<Vec<&str>, String> {
    let segments: Vec<&str> = path.split('/').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err("repository link has an empty path segment".to_string());
    }
    Ok(segments)
}

fn is_web_subpath_segment(segment: &str) -> bool {
    matches!(
        segment,
        "-" | "src"
            | "raw"
            | "blob"
            | "tree"
            | "issues"
            | "pulls"
            | "pull"
            | "wiki"
            | "releases"
            | "actions"
            | "commit"
            | "commits"
            | "compare"
            | "settings"
            | "branches"
            | "tags"
            | "archive"
            | "projects"
            | "packages"
            | "graphs"
            | "network"
            | "stargazers"
            | "watchers"
            | "milestones"
            | "_git"
    )
}

fn is_valid_github_owner(owner: &str) -> bool {
    let bytes = owner.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_GITHUB_OWNER_LEN
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        && !owner.contains("--")
}

fn is_valid_github_repo_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_GITHUB_REPO_LEN
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        && name != "."
        && name != ".."
}

fn is_valid_namespace_segment(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_GENERIC_SEGMENT_LEN
        && !segment.starts_with('-')
        && !segment.ends_with('-')
        && !segment.bytes().all(|byte| byte == b'.')
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn is_valid_sourcehut_user(user: &str) -> bool {
    let bytes = user.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_GENERIC_SEGMENT_LEN
        && !user.starts_with('-')
        && !user.ends_with('-')
        && !user.bytes().all(|byte| byte == b'.')
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn is_valid_repo_name(name: &str, max_len: usize) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= max_len
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        && name != "."
        && name != ".."
}
