use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

use crate::shared::platform::{Os, Platform};

/// Open the target with the application prescribed by the OS
fn open_with_os(platform: &Platform, target: &OsStr) -> Result<()> {
    match platform.os() {
        #[cfg(windows)]
        Os::Windows => super::windows::shell_open(target),
        #[cfg(not(windows))]
        Os::Windows => Err(anyhow!("This binary is not built for Windows")),
        Os::Linux => run_opener("xdg-open", target),
        Os::MacOS => run_opener("open", target),
    }
}

/// Run the command that opens the target
fn run_opener(program: &str, target: &OsStr) -> Result<()> {
    let status = Command::new(program)
        .arg(target)
        .status()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => anyhow!("{program} is not installed"),
            _ => e.into(),
        })?;

    if !status.success() {
        return Err(anyhow!("{program} failed ({status})"));
    }

    Ok(())
}

pub trait Open {
    /// Open the file, url, etc.
    fn open(&self) -> Result<()>;
}

pub struct Browser {
    url: String,
    platform: Platform,
}

impl Browser {
    pub fn new(url: String, platform: Platform) -> Self {
        Self { url, platform }
    }
}

impl Open for Browser {
    fn open(&self) -> Result<()> {
        open_with_os(&self.platform, self.url.as_ref())
            .with_context(|| format!("Failed to open url: {}", self.url))
    }
}

pub struct File {
    file: PathBuf,
    platform: Platform,
}

impl File {
    pub fn new(file: PathBuf, platform: Platform) -> Self {
        Self { file, platform }
    }
}

impl Open for File {
    fn open(&self) -> Result<()> {
        open_with_os(&self.platform, self.file.as_ref())
            .with_context(|| format!("Failed to open file: {}", self.file.display()))
    }
}
