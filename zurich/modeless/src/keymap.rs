use serde::{Deserialize, Serialize};
use zurich_input::{keymap, keymap::Keymap};

use crate::StandardCommand;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelessKeymap(pub(crate) Keymap<StandardCommand>);

impl ModelessKeymap {
    pub fn empty() -> Self {
        Self(Keymap::default())
    }

    pub fn new(keymap: Keymap<StandardCommand>) -> Self {
        Self(keymap)
    }

    pub fn preset() -> Self {
        Self::new(keymap! {
            Mod+A = StandardCommand::SelectAll,
            ArrowLeft = StandardCommand::MoveCharLeft,
            ArrowRight = StandardCommand::MoveCharRight,
            Shift+ArrowLeft = StandardCommand::ExtendCharLeft,
            Shift+ArrowRight = StandardCommand::ExtendCharRight,
        })
    }

    pub fn overwrite(&mut self, top: Self) {
        self.0.overwrite(top.0);
    }

    pub fn overwriting(mut self, top: Self) -> Self {
        self.overwrite(top);
        self
    }
}
