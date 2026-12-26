use std::path::PathBuf;

use anyhow::Result;
use clap::Args;

use crate::open::{
    git::get_remote_url,
    launch::{Browser, Open},
};
use crate::shared::platform::Platform;

#[derive(Args, Clone, Debug)]
pub struct GitArgs {
    /// Directory in the git project (defaults to the current directory)
    #[arg(default_value = ".", hide_default_value = true)]
    dir: PathBuf,
}

pub fn run(args: &GitArgs) -> Result<()> {
    let platform = Platform::get()?;
    let url = get_remote_url(&args.dir)?;
    Browser::new(url, platform).open()
}
