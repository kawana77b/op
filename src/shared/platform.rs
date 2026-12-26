use std::str::FromStr;

use anyhow::Result;
use strum_macros::EnumString;

#[derive(PartialEq, EnumString)]
pub enum Os {
    #[strum(serialize = "windows")]
    Windows,
    #[strum(serialize = "linux")]
    Linux,
    #[strum(serialize = "macos")]
    MacOS,
}

pub struct Platform {
    os: Os,
}

impl Platform {
    fn new(os: Os) -> Self {
        Self { os }
    }

    /// Get the current platform. If the platform is not supported, return an error.
    pub fn get() -> Result<Self> {
        match Os::from_str(std::env::consts::OS) {
            Ok(os) => Ok(Platform::new(os)),
            Err(_) => Err(anyhow::anyhow!("Unsupported platform")),
        }
    }

    pub fn os(&self) -> &Os {
        &self.os
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_ok() {
        assert_eq!(Os::from_str("windows").unwrap().eq(&Os::Windows), true);
        assert_eq!(Os::from_str("linux").unwrap().eq(&Os::Linux), true);
        assert_eq!(Os::from_str("macos").unwrap().eq(&Os::MacOS), true);
    }

    #[test]
    fn test_os_not_supported_now() {
        assert_eq!(Os::from_str("haiku").is_err(), true);
    }
}
