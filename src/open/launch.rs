use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

use crate::shared::platform::{Os, Platform};

/// Returns the program and its leading arguments required to 'open' for each OS, like `xdg-open` for Linux
fn get_os_specific_open_command(os: &Os) -> (&'static str, &'static [&'static str]) {
    match os {
        Os::Windows => ("rundll32.exe", &["url.dll,FileProtocolHandler"]),
        Os::Linux => ("xdg-open", &[]),
        Os::MacOS => ("open", &[]),
    }
}

/// Open the target with the command prescribed by the OS
fn open_with_os(platform: &Platform, target: &OsStr) -> Result<()> {
    let (program, args) = get_os_specific_open_command(platform.os());
    let status = Command::new(program)
        .args(args)
        .arg(target)
        .status()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => anyhow!("{program} is not installed"),
            _ => e.into(),
        })?;
    // The exit code of rundll32 does not tell whether the target was opened.
    if !status.success() && *platform.os() != Os::Windows {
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
