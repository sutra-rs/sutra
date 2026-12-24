use serde::{Deserialize, Serialize};
use sutra_engine::Buffer;
use sutra_zurich::bus::{Event, Flow};

use crate::{Bindings, keymap, keymap::Keymap};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelixCommand {
    Insert,
    MoveCharLeft,
    MoveCharRight,
}

#[derive(Serialize, Deserialize)]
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
                ArrowLeft = HelixCommand::MoveCharLeft;
                ArrowRight = HelixCommand::MoveCharRight;
            },
            insert: keymap! {},
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub enum HelixMode {
    #[default]
    Normal,
    Insert,
}

#[derive(Default)]
pub struct Helix {
    keymaps: HelixKeymaps,
    mode: HelixMode,
}

impl Helix {
    pub fn new(keymaps: HelixKeymaps) -> Self {
        Self {
            keymaps,
            ..Helix::default()
        }
    }
}

impl Bindings for Helix {
    type Command = HelixCommand;

    fn keymap(&self) -> Option<&Keymap<Self::Command>> {
        match self.mode {
            HelixMode::Normal => Some(&self.keymaps.normal),
            HelixMode::Insert => Some(&self.keymaps.insert),
        }
    }

    fn execute(&mut self, cmd: Self::Command, buf: &mut Buffer) -> Flow {
        match cmd {
            HelixCommand::Insert => self.mode = HelixMode::Insert,
            HelixCommand::MoveCharLeft => buf.move_selection(-1, false),
            HelixCommand::MoveCharRight => buf.move_selection(1, false),
        }
        Flow::Consume
    }

    fn fallback(&mut self, event: Event<'_>, _buf: &mut Buffer) -> Flow {
        match (&self.mode, event) {
            (
                HelixMode::Normal,
                Event::Key(_) | Event::Text(_) | Event::Compose(_) | Event::Delete(_),
            ) => Flow::Consume,
            _ => Flow::Pass,
        }
    }
}
