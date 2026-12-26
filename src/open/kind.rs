use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use http::Uri;

#[derive(Debug, PartialEq)]
pub enum ParamKind {
    /// Absolute path of the directory to open
    FilePath(PathBuf),
    Url(String),
}

/// Resolve an existing path to the directory to open. For a file, that is the directory containing it.
fn resolve_dir(path: &Path) -> Result<PathBuf> {
    // Make it absolute first: the parent of a bare file name like `foo.txt` is an empty path.
    let full_path = std::path::absolute(path)
        .with_context(|| format!("Failed to resolve path: {}", path.display()))?;
    if full_path.is_dir() {
        return Ok(full_path);
    }

    let parent = full_path
        .parent()
        .ok_or_else(|| anyhow!("No parent directory: {}", full_path.display()))?;

    Ok(parent.to_path_buf())
}

fn is_http_url(value: &str) -> bool {
    value.parse::<Uri>().is_ok_and(|uri| {
        uri.scheme_str()
            .is_some_and(|s| s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https"))
    })
}

/// Determine whether the value is an existing path or a url. An existing path takes precedence.
pub fn determine(value: &OsStr) -> Result<ParamKind> {
    let path = Path::new(value);
    if path.exists() {
        return resolve_dir(path).map(ParamKind::FilePath);
    }

    // Keep the url as typed, because `Uri` drops the fragment (#...).
    match value.to_str().map(str::trim) {
        Some(url) if is_http_url(url) => Ok(ParamKind::Url(url.to_string())),
        _ => Err(anyhow!(
            "Not an existing path or an http(s) URL: {}",
            path.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `cargo test` runs in the package root, so relative paths are resolved from there.
    fn root() -> PathBuf {
        std::env::current_dir().unwrap()
    }

    #[test]
    fn test_determine_path() {
        let cases = [
            (".", root()),
            ("src", root().join("src")),
            ("Cargo.toml", root()),
            ("src/main.rs", root().join("src")),
        ];
        for (value, expected) in cases {
            let kind = determine(OsStr::new(value)).unwrap();
            assert_eq!(kind, ParamKind::FilePath(expected), "{value}");
        }
    }

    #[test]
    fn test_determine_url() {
        for url in [
            "https://foobar.com",
            "HTTPS://foobar.com",
            "https://foobar.com/search?q=rust&hl=ja",
            "https://foobar.com/docs#section",
            "https://foobar.photography/",
            "http://localhost:3000",
            "http://127.0.0.1:8080/foo",
        ] {
            let kind = determine(OsStr::new(url)).unwrap();
            assert_eq!(kind, ParamKind::Url(url.to_string()));
        }
    }

    #[test]
    fn test_determine_invalid() {
        for value in ["", "no-such-file", "foobar.com", "ftp://foobar.com"] {
            assert!(determine(OsStr::new(value)).is_err(), "{value}");
        }
    }
}
