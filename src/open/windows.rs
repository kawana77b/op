use std::ffi::OsStr;
use std::io;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null;

use anyhow::Result;
use windows_sys::Win32::System::Com::{
    CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Open the target with the application associated by the shell.
///
/// The API is called directly because `rundll32 url.dll,FileProtocolHandler` only accepts the ANSI
/// code page, which breaks other characters in a path, and never reports a failure.
pub fn shell_open(target: &OsStr) -> Result<()> {
    let file = to_shell_file(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // NOASYNC is required because the process exits right after the call.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: file.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };

    // SAFETY: `info` is fully initialized, and `file` is null-terminated and outlives the call.
    let succeeded = unsafe {
        // Shell extensions may need COM. If this fails, the shell can still open most targets.
        CoInitializeEx(
            null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        );

        ShellExecuteExW(&mut info)
    };

    if succeeded == 0 {
        return Err(io::Error::last_os_error().into());
    }

    Ok(())
}

/// Convert to a null-terminated UTF-16 string.
fn to_shell_file(target: &OsStr) -> Vec<u16> {
    let path = Path::new(target);

    // Without a trailing separator, the shell may run `foo.exe` next to the directory `foo`.
    let target = if path.is_dir() {
        path.join("").into_os_string()
    } else {
        target.to_os_string()
    };

    target.encode_wide().chain(once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell_file(target: &str) -> String {
        let file = to_shell_file(OsStr::new(target));
        String::from_utf16(file.strip_suffix(&[0]).unwrap()).unwrap()
    }

    #[test]
    fn test_to_shell_file() {
        // Only an existing directory gets a trailing separator.
        assert_eq!(shell_file("src"), r"src\");
        assert_eq!(shell_file(r"src\"), r"src\");
        assert_eq!(
            shell_file("https://foobar.com/日本語/😀"),
            "https://foobar.com/日本語/😀"
        );
    }

    #[test]
    fn test_shell_open_reports_failure() {
        assert!(shell_open(OsStr::new(r"C:\no-such-dir\no-such-file")).is_err());
    }
}
