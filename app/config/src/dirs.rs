

use std::{env, path::PathBuf};

use crate::{ConfigError, Result};

pub const CONFIG_DIR_NAME: &str = "sutra";
pub const ENV_CONFIG_FOLDER: &str = "EDITOR_CONFIG_FOLDER";

pub fn config_dir() -> Result<PathBuf> {
    if let Ok(dir) = env::var(ENV_CONFIG_FOLDER) {
        return Ok(dir.into());
    }

    let dir = dirs::config_dir()
        .ok_or(ConfigError::NoConfigFolder)?
        .join(CONFIG_DIR_NAME);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn config_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}
