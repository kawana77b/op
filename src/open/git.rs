use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

/// Convert a git remote to a url that can be opened in a browser, like https://github.com/foo/bar.
/// Returns `None` if the remote is not on a web host, such as a local path.
fn to_web_url(remote: &str) -> Option<String> {
    let (scheme, authority, path) = match remote.split_once("://") {
        Some((scheme, rest)) => {
            let (authority, path) = rest.split_once('/')?;
            match scheme {
                "http" | "https" => (scheme, authority, path),
                // The port is for ssh, so it is meaningless to a browser.
                "ssh" => ("https", strip_port(authority), path),
                _ => return None,
            }
        }
        // scp-like syntax: [user@]host:path
        None => {
            let (authority, path) = remote.split_once(':')?;
            // As git does, treat it as a local path if a slash precedes the colon.
            // A single letter is a Windows drive.
            if authority.contains('/') || authority.len() == 1 {
                return None;
            }
            ("https", authority, path)
        }
    };

    // Drop the user info: it may contain an access token.
    let host = authority.rsplit('@').next()?;
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{host}/{path}"))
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
        .arg(dir)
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
        ] {
            assert_eq!(to_web_url(remote), None, "{remote}");
        }
    }
}
