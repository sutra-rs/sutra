use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use crate::dirs::{ENV_CONFIG_FOLDER, config_file};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use strum::{Display, EnumIs, EnumString};
use thiserror::Error;

mod dirs;
mod keymap;

pub use crate::keymap::Keymaps;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub style: EditingStyle,
    #[serde(with = "jiff::fmt::serde::tz::required")]
    pub timezone: TimeZone,
}

impl Settings {
    pub fn from_disk() -> Result<Settings> {
        from_disk(config_file()?, true)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: EditingStyle::default(),
            timezone: TimeZone::system(),
        }
    }
}

#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Display, EnumIs, EnumString,
)]
#[serde(rename_all = "snake_case")]
pub enum EditingStyle {
    #[default]
    Standard,
    Helix,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O config error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Config write error: {0}")]
    Ser(#[from] toml::ser::Error),
    #[error("Config parse error: {0}")]
    De(#[from] toml::de::Error),
    #[error(
        "No config directory could be inferred for this operating system. Set {ENV_CONFIG_FOLDER} to override it."
    )]
    NoConfigFolder,
}

pub type Result<T> = std::result::Result<T, ConfigError>;

fn from_disk<T>(path: PathBuf, create: bool) -> Result<T>
where
    T: Serialize + DeserializeOwned + Default,
{
    if !path.exists() {
        let default = T::default();
        if create {
            let mut file = File::create_new(path)?;
            let str = toml::to_string_pretty(&default)?;
            file.write_all(str.as_bytes())?;
        }
        return Ok(default);
    }
    let contents = fs::read_to_string(path)?;
    let parsed = toml::from_str(&contents)?;
    Ok(parsed)
}
