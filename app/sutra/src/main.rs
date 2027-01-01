use std::path::PathBuf;

use clap::Parser;
use sutra_config::Config;
use sutra_core::Workspace;

#[derive(Parser)]
pub struct Cli {
    path: PathBuf,
}

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _tokio = zgui::tokio::install()?;

    let cli = Cli::parse();

    let config = Config::load()?;
    let workspace = Workspace::monitoring(cli.path)?;

    sutra_ui::launch(config, workspace)?;
    Ok(())
}
