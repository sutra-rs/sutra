use std::path::PathBuf;

use clap::Parser;
use sutra_config::Settings;
use sutra_core::Workspace;

#[derive(Parser)]
pub struct Cli {
    path: PathBuf,
}

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _tokio = zgui::tokio::install()?;

    let cli = Cli::parse();
    // todo: improve
    let settings = Settings::from_disk().unwrap();
    let workspace = Workspace::new(cli.path, settings);

    sutra_ui::launch(workspace)?;
    Ok(())
}
