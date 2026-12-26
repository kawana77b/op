//! Run the real binary with a fake opener, so nothing is actually opened.
//! Windows is excluded because it calls the shell API, which cannot be replaced.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const OPENER: &str = if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};

/// A temporary directory holding the fake opener in `bin` and the working directory `work`
struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("work")).unwrap();
        // The current directory of a child process is reported without symbolic links.
        let root = root.canonicalize().unwrap();
        Self { root }
    }

    /// Install an opener that records its arguments and exits with the code
    fn with_opener(self, exit_code: i32) -> Self {
        let path = self.root.join("bin").join(OPENER);
        let script =
            format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >\"$OP_TEST_LOG\"\nexit {exit_code}\n");
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        self
    }

    fn work(&self) -> PathBuf {
        self.root.join("work")
    }

    fn op<S: AsRef<OsStr>>(&self, args: &[S]) -> Output {
        let mut path = self.root.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap());
        self.op_with_path(args, &path)
    }

    fn op_with_path<S: AsRef<OsStr>>(&self, args: &[S], path: &OsStr) -> Output {
        Command::new(env!("CARGO_BIN_EXE_op"))
            .args(args)
            .current_dir(self.work())
            .env("PATH", path)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("OP_TEST_LOG", self.root.join("log"))
            .output()
            .unwrap()
    }

    /// Run op successfully and return the argument passed to the opener
    fn opened<S: AsRef<OsStr>>(&self, args: &[S]) -> OsString {
        let output = self.op(args);
        assert!(output.status.success(), "{output:?}");
        let mut log = fs::read(self.root.join("log")).unwrap();
        assert_eq!(log.pop(), Some(b'\n'));
        OsString::from_vec(log)
    }

    /// Run git in the working directory, ignoring the user's configuration
    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(self.work())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn opens_directory() {
    let sandbox = Sandbox::new("opens_directory").with_opener(0);
    let work = sandbox.work();
    let dir = work.join("日本語 & 'dir' #1 %20");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("foo.txt"), "").unwrap();
    fs::write(work.join("foo.txt"), "").unwrap();

    assert_eq!(sandbox.opened::<&str>(&[]), work);
    assert_eq!(sandbox.opened(&["foo.txt"]), work);
    assert_eq!(sandbox.opened(&[&dir]), dir);
    assert_eq!(sandbox.opened(&[dir.strip_prefix(&work).unwrap()]), dir);
    assert_eq!(sandbox.opened(&[dir.join("foo.txt")]), dir);
}

#[test]
fn opens_directory_with_special_name() {
    let sandbox = Sandbox::new("opens_directory_with_special_name").with_opener(0);
    for name in ["git", "-dir"] {
        fs::create_dir(sandbox.work().join(name)).unwrap();
    }
    // The absolute path keeps the opener from taking the name as an option.
    assert_eq!(sandbox.opened(&["--", "-dir"]), sandbox.work().join("-dir"));
    assert_eq!(sandbox.opened(&["./git"]), sandbox.work().join("git"));
}

// File names on macOS must be valid UTF-8.
#[cfg(target_os = "linux")]
#[test]
fn opens_directory_not_in_utf8() {
    let sandbox = Sandbox::new("opens_directory_not_in_utf8").with_opener(0);
    let dir = sandbox.work().join(OsString::from_vec(vec![0x93, 0xfa]));
    fs::create_dir(&dir).unwrap();
    assert_eq!(sandbox.opened(&[&dir]), dir);
}

#[test]
fn opens_url_as_typed() {
    let sandbox = Sandbox::new("opens_url_as_typed").with_opener(0);
    for url in [
        "https://foobar.com/search?q=rust&hl=ja#section",
        "https://日本語.jp/",
        "https://foobar.com/$(whoami)",
    ] {
        assert_eq!(sandbox.opened(&[url]), url);
    }
}

#[test]
fn opens_git_remote() {
    let sandbox = Sandbox::new("opens_git_remote").with_opener(0);
    let url = "https://github.com/foo/bar";
    sandbox.git(&["init"]);
    sandbox.git(&["remote", "add", "origin", "git@github.com:foo/bar.git"]);
    fs::create_dir(sandbox.work().join("sub")).unwrap();

    assert_eq!(sandbox.opened(&["git"]), url);
    assert_eq!(sandbox.opened(&["git", "sub"]), url);
}

#[test]
fn fails_without_git_remote() {
    let sandbox = Sandbox::new("fails_without_git_remote").with_opener(0);
    sandbox.git(&["init"]);
    let output = sandbox.op(&["git"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Failed to get remote url"));
    assert!(!sandbox.root.join("log").exists());
}

#[test]
fn fails_for_invalid_argument() {
    let sandbox = Sandbox::new("fails_for_invalid_argument").with_opener(0);
    let output = sandbox.op(&["no-such-file"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("no-such-file"));
    assert!(!sandbox.root.join("log").exists());
}

#[test]
fn fails_when_opener_fails() {
    let sandbox = Sandbox::new("fails_when_opener_fails").with_opener(3);
    let output = sandbox.op(&["."]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains(&format!("{OPENER} failed")));
}

#[test]
fn fails_when_opener_or_git_is_missing() {
    let sandbox = Sandbox::new("fails_when_opener_or_git_is_missing");
    let empty = sandbox.root.join("bin");

    let output = sandbox.op_with_path(&["."], empty.as_os_str());
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains(&format!("{OPENER} is not installed")));

    let output = sandbox.op_with_path(&["git"], empty.as_os_str());
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("git is not installed"));
}
