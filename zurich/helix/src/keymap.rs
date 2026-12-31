use serde::{Deserialize, Serialize};
use zurich_input::{keymap, keymap::Keymap};

use crate::HelixCommand;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HelixKeymaps {
    pub normal: Keymap<HelixCommand>,
    pub insert: Keymap<HelixCommand>,
    pub select: Keymap<HelixCommand>,
}

impl HelixKeymaps {
    pub fn preset() -> Self {
        Self {
            normal: keymap! {
                I = HelixCommand::Insert,
                V = HelixCommand::Select,
                D = HelixCommand::Delete,
                H = HelixCommand::MoveCharLeft,
                L = HelixCommand::MoveCharRight,
                ArrowLeft = HelixCommand::MoveCharLeft,
                ArrowRight = HelixCommand::MoveCharRight,
            },
            insert: keymap! {
                Escape = HelixCommand::Normal,
                ArrowLeft = HelixCommand::MoveCharLeft,
                ArrowRight = HelixCommand::MoveCharRight,
            },
            select: keymap! {
                Escape x = HelixCommand::Normal,
                I = HelixCommand::Insert,
                D = HelixCommand::Delete,
                H = HelixCommand::ExtendCharLeft,
                L = HelixCommand::ExtendCharRight,
                ArrowLeft = HelixCommand::ExtendCharLeft,
                ArrowRight = HelixCommand::ExtendCharRight,
            },
        }
    }

    pub fn overwrite(&mut self, top: Self) {
        self.normal.overwrite(top.normal);
        self.insert.overwrite(top.insert);
        self.select.overwrite(top.select);
    }

    pub fn overwriting(mut self, top: Self) -> Self {
        self.overwrite(top);
        self
    }
}
