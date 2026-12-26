use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

use super::kind::{is_http_url, restore_trailing_separator};

/// Convert a git remote to a url that can be opened in a browser, like https://github.com/foo/bar.
/// Returns `None` if the remote is not on a web host, such as a local path.
fn to_web_url(remote: &str) -> Option<String> {
    let (scheme, authority, path) = match remote.split_once("://") {
        Some((scheme, rest)) => {
            let (authority, path) = rest.split_once('/')?;
            match scheme {
                "http" | "https" => (scheme, authority, path),
                // The port is for ssh, so it is meaningless to a browser.
                "ssh" | "git+ssh" | "ssh+git" => ("https", strip_port(authority), path),
                _ => return None,
            }
        }
        // scp-like syntax: [user@]host:path
        None => {
            // The colons in an IPv6 address, like [::1], are not the separator.
            let start = remote.find("]:").map_or(0, |i| i + 1);
            let (authority, path) = remote.split_at(start + remote[start..].find(':')?);
            let path = &path[1..];
            // As git does, treat it as a local path if a slash precedes the colon.
            // A single letter is a Windows drive.
            // A double colon is a remote helper, like `codecommit::ap-northeast-1://foo`.
            if authority.contains('/') || authority.len() == 1 || path.starts_with(':') {
                return None;
            }
            ("https", authority, path)
        }
    };

    // Drop the user info: it may contain an access token.
    let host = to_web_host(authority.rsplit('@').next()?);
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{host}/{path}")).filter(|url| is_http_url(url))
}

/// Some hosts provide ssh over the HTTPS port on a dedicated host name, which serves no web pages.
fn to_web_host(host: &str) -> &str {
    match host {
        "ssh.github.com" => "github.com",
        "altssh.gitlab.com" => "gitlab.com",
        "altssh.bitbucket.org" => "bitbucket.org",
        _ => host,
    }
}

fn strip_port(authority: &str) -> &str {
    match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => authority,
    }
}

/// Get the web url of the remote `origin` of the git repository that `dir` belongs to.
pub fn get_remote_url(dir: &Path) -> Result<String> {
    // Let git find the repository, so that subdirectories, worktrees and submodules also work.
    let output = Command::new("git")
        .arg("-C")
        .arg(restore_trailing_separator(dir.as_os_str()).as_ref())
        .args(["remote", "get-url", "origin"])
        .output()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => anyhow!("git is not installed"),
            _ => e.into(),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("Failed to get remote url: {}", stderr.trim()));
    }

    let remote = String::from_utf8(output.stdout).context("Failed to get remote url")?;
    to_web_url(remote.trim())
        .ok_or_else(|| anyhow!("The remote `origin` cannot be opened in a browser"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_web_url() {
        for remote in [
            "git@github.com:foo/bar.git",
            "git@github.com:foo/bar",
            "github.com:foo/bar.git",
            "ssh://git@github.com/foo/bar.git",
            "ssh://git@github.com:22/foo/bar.git",
            "ssh://git@ssh.github.com:443/foo/bar.git",
            "git+ssh://git@github.com/foo/bar.git",
            "git@github.com:/foo/bar.git",
            "https://github.com/foo/bar.git",
            "https://github.com/foo/bar",
            "https://github.com/foo/bar/",
            "https://user:token@github.com/foo/bar.git",
        ] {
            assert_eq!(
                to_web_url(remote).as_deref(),
                Some("https://github.com/foo/bar"),
                "{remote}"
            );
        }
        // The scheme and port of an http remote are kept.
        assert_eq!(
            to_web_url("http://localhost:3000/foo/bar.git").as_deref(),
            Some("http://localhost:3000/foo/bar")
        );
        for remote in ["git@[::1]:foo/bar.git", "ssh://git@[::1]:22/foo/bar.git"] {
            assert_eq!(
                to_web_url(remote).as_deref(),
                Some("https://[::1]/foo/bar"),
                "{remote}"
            );
        }
    }

    #[test]
    fn test_to_web_url_not_on_web() {
        for remote in [
            "/srv/git/bar.git",
            "../bar.git",
            "./foo:bar",
            r"C:\git\bar",
            "C:/git/bar",
            "file:///srv/git/bar.git",
            r"\\server\share\bar.git",
            "codecommit::ap-northeast-1://bar",
            "codecommit::bar",
            "https://github.com",
            "git@github.com:",
            "",
        ] {
            assert_eq!(to_web_url(remote), None, "{remote}");
        }
    }
}
