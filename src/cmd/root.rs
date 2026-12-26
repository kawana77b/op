use std::ffi::OsString;

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::cmd::git;
use crate::open::kind::{determine, ParamKind};
use crate::open::launch::{Browser, File, Open};
use crate::shared::platform::Platform;

/// Open the file path or web address in the prescribed file explorer or browser
///
/// - This command works only on Windows, Mac, and Linux.
/// - If no arguments are given, it opens the current directory with the specified filer.
/// - If a file path is given, the directory will be opened with the specified filer.
#[derive(Parser, Debug)]
#[command(version, verbatim_doc_comment, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Commands>,
    /// File path or http(s) URL to open (defaults to the current directory)
    #[arg(default_value = ".", hide_default_value = true)]
    file: OsString,
}

#[derive(Subcommand, Clone, Debug)]
enum Commands {
    /// Open the git remote repository in the current directory or the directory given as argument in a browser
    Git(git::GitArgs),
}

/// Execute the command.
pub fn execute() -> Result<()> {
    pre_run()?;
    let cli = Cli::parse();
    let result = match &cli.cmd {
        Some(Commands::Git(args)) => git::run(args),
        None => run(&cli),
    };
    result.inspect_err(|e| eprintln!("Error: {e:#}"))
}

fn run(args: &Cli) -> Result<()> {
    let platform = Platform::get()?;
    match determine(&args.file)? {
        ParamKind::FilePath(path) => File::new(path, platform).open(),
        ParamKind::Url(url) => Browser::new(url, platform).open(),
    }
}

fn pre_run() -> Result<()> {
    // Check if the platform is supported (Windows, Mac, Linux is OK)
    match Platform::get() {
        Ok(_) => Ok(()),
        Err(e) => {
            eprintln!(
                "Sorry, this tool is not compatible with the OS of the machine it is running on."
            );
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args() {
        for args in [
            &["op"][..],
            &["op", "src"],
            &["op", "git"],
            &["op", "git", "src"],
        ] {
            assert!(Cli::try_parse_from(args).is_ok(), "{args:?}");
        }
        // The path before the subcommand must not be silently ignored.
        assert!(Cli::try_parse_from(["op", "src", "git"]).is_err());
    }
}
