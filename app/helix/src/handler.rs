use sutra_engine::Buffer;
use sutra_input::{Bindings, keymap::Keymap};
use sutra_zurich::bus::{Event, Flow};
use zgui::prelude::*;

use crate::{HelixCommand, HelixMode, keymap::HelixKeymaps};

#[derive(Debug)]
pub struct HelixHandler {
    keymaps: HelixKeymaps,
    mode: RwSignal<HelixMode>,
}

impl HelixHandler {
    pub fn new(keymaps: HelixKeymaps, mode: RwSignal<HelixMode>) -> Self {
        Self { keymaps, mode }
    }
}

impl Bindings for HelixHandler {
    type Command = HelixCommand;

    fn keymap(&self) -> Option<&Keymap<Self::Command>> {
        match self.mode.get_untracked() {
            HelixMode::Normal => Some(&self.keymaps.normal),
            HelixMode::Insert => Some(&self.keymaps.insert),
        }
    }

    fn execute(&mut self, cmd: Self::Command, buf: &mut Buffer) -> Flow {
        match cmd {
            HelixCommand::Insert => self.mode.set(HelixMode::Insert),
            HelixCommand::Normal => self.mode.set(HelixMode::Normal),
            HelixCommand::Delete => buf.delete(),
            HelixCommand::MoveCharLeft => buf.move_selection(-1, false),
            HelixCommand::MoveCharRight => buf.move_selection(1, false),
        }
        Flow::Consume
    }

    fn fallback(&mut self, event: Event<'_>, _buf: &mut Buffer) -> Flow {
        match (self.mode.get_untracked(), event) {
            (
                HelixMode::Normal,
                Event::Key(_) | Event::Text(_) | Event::Compose(_) | Event::Delete(_),
            ) => Flow::Consume,
            _ => Flow::Pass,
        }
    }
}
