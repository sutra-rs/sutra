use std::{collections::HashMap, path::PathBuf, sync::Arc};

use reactive_stores::Store;
use sutra_files::{FileId, Files};
use thiserror::Error;

#[derive(Clone, Store)]
pub struct Workspace {
    pub root: PathBuf,
    panes: HashMap<PaneId, Pane>,
    active_pane: Option<PaneId>,
    #[store(skip)]
    files: Arc<Files>,
}

impl Workspace {
    pub fn frozen(_root: PathBuf) -> sutra_files::Result<Self> {
        todo!()
    }

    pub fn monitoring(root: PathBuf) -> sutra_files::Result<Self> {
        Ok(Workspace {
            active_pane: None,
            panes: HashMap::new(),
            files: Arc::new(Files::monitoring(&root)?),
            root,
        })
    }

    pub fn add_pane(&mut self, pane: Pane) -> PaneId {
        let id = self.panes.len() as PaneId;
        self.panes.insert(id, pane);
        id
    }

    pub fn get_pane(&self, id: PaneId) -> Option<&Pane> {
        self.panes.get(&id)
    }

    pub fn files(&self) -> Arc<Files> {
        self.files.clone()
    }
}

type PaneId = u32;

#[derive(Clone, Debug, Store)]
pub enum Pane {
    Doc(Document),
}

impl Pane {}

#[derive(Clone, Debug, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    Read,
    Write,
    #[default]
    Preview,
}

#[derive(Clone, Debug, Store)]
pub struct Document {
    pub file_id: FileId,
    pub name: String,
    pub mode: ViewMode,
}

impl Document {
    pub fn new(file_id: FileId, name: String) -> Self {
        Document {
            file_id,
            name,
            mode: ViewMode::default(),
        }
    }
}

pub type Result<T> = std::result::Result<T, SutraError>;

#[derive(Debug, Error)]
pub enum SutraError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}
