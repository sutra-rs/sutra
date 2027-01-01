use std::{
    fs::{self},
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::dirs::{ENV_CONFIG_FOLDER, config_dir};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use strum::{Display, EnumIs, EnumString};
use sutra_files::{Content, Files, FilesSnapshot};
use thiserror::Error;
use zgui::{prelude::*, tokio::spawn_watch};
use zurich_helix::HelixKeymaps;
use zurich_modeless::ModelessKeymap;

mod dirs;

pub struct Config {
    dir: PathBuf,
    files: Arc<Files>,
    pub settings: Settings,
    pub keymaps: Keymaps,
}

impl Config {
    pub fn load() -> Result<Self> {
        let dir = fs::canonicalize(config_dir()?)?;
        let files = Arc::new(Files::monitoring(&dir)?);
        let snap = files.current();
        Ok(Self {
            settings: parse(&snap, &dir.join("config.toml"))?,
            keymaps: parse(&snap, &dir.join("keymaps.toml"))?,
            dir,
            files,
        })
    }

    pub fn watch(&self) -> LiveConfig {
        LiveConfig {
            settings: follow(
                &self.files,
                self.dir.join("config.toml"),
                self.settings.clone(),
            ),
            keymaps: follow(
                &self.files,
                self.dir.join("keymaps.toml"),
                self.keymaps.clone(),
            ),
            _files: StoredValue::new(self.files.clone()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct LiveConfig {
    pub settings: ReadSignal<Settings>,
    pub keymaps: ReadSignal<Keymaps>,
    _files: StoredValue<Arc<Files>>,
}

fn follow<T>(files: &Files, path: PathBuf, initial: T) -> ReadSignal<T>
where
    T: DeserializeOwned + Default + PartialEq + Send + Sync + 'static,
{
    let (read, write) = signal(initial);
    spawn_watch(files.subscribe(), move |snap| match parse(&snap, &path) {
        Ok(new) => {
            if read.try_with_untracked(|old| *old != new) == Some(true) {
                write.try_set(new);
            }
        }
        Err(e) => eprintln!("{}: {e}", path.display()),
    });
    read
}

fn parse<T: DeserializeOwned + Default>(snap: &FilesSnapshot, path: &Path) -> Result<T> {
    let Some(file) = snap.id_of(path).and_then(|id| snap.get(id)) else {
        return Ok(T::default());
    };
    Ok(match &file.content {
        Content::Buffer(rope) => toml::from_str(&rope.to_string())?,
        Content::Disk(bytes) => toml::from_slice(bytes)?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub style: EditingStyle,
    #[serde(with = "jiff::fmt::serde::tz::required")]
    pub timezone: TimeZone,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: EditingStyle::default(),
            timezone: TimeZone::system(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keymaps {
    pub standard: ModelessKeymap,
    pub helix: HelixKeymaps,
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
    #[error("Config subscribing error: {0}")]
    Files(#[from] sutra_files::FileError),
    #[error(
        "No config directory could be inferred for this operating system. Set {ENV_CONFIG_FOLDER} to override it."
    )]
    NoConfigFolder,
}

pub type Result<T> = std::result::Result<T, ConfigError>;
