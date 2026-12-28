use serde::{Deserialize, Serialize};
use zurich_input::{keymap, keymap::{Keymap}};

use crate::HelixCommand;

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HelixKeymaps {
    pub normal: Keymap<HelixCommand>,
    pub insert: Keymap<HelixCommand>,
}

impl HelixKeymaps {
    pub fn overwrite(&mut self, user: Self) {
        self.normal.overwrite(user.normal);
        self.insert.overwrite(user.insert);
    }
}

impl Default for HelixKeymaps {
    fn default() -> Self {
        Self {
            normal: keymap! {
                I = HelixCommand::Insert;
                D = HelixCommand::Delete;
                ArrowLeft = HelixCommand::MoveCharLeft;
                ArrowRight = HelixCommand::MoveCharRight;
            },
            insert: keymap! {
                Escape = HelixCommand::Normal;
                ArrowLeft = HelixCommand::MoveCharLeft;
                ArrowRight = HelixCommand::MoveCharRight;
            },
        }
    }
}
