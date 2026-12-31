use serde::{Deserialize, Serialize};
use zurich_input::{keymap, keymap::Keymap};

use crate::HelixCommand;

#[derive(Debug, Serialize, Deserialize, Default)]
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
                D = HelixCommand::Delete,
                ArrowLeft = HelixCommand::MoveCharLeft,
                ArrowRight = HelixCommand::MoveCharRight,
            },
            insert: keymap! {
                Escape = HelixCommand::Normal,
                ArrowLeft = HelixCommand::MoveCharLeft,
                ArrowRight = HelixCommand::MoveCharRight,
            },
            select: keymap! {
                Escape = HelixCommand::Normal,
                ArrowLeft = HelixCommand::MoveCharLeft,
                ArrowRight = HelixCommand::MoveCharRight,
            }
        }
    }

    pub fn overwrite(&mut self, user: Self) {
        self.normal.overwrite(user.normal);
        self.insert.overwrite(user.insert);
        self.select.overwrite(user.select);
    }
}
