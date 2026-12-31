use zurich::bus::Flow;
use zurich_engine::Buffer;
use zurich_input::{Bindings, keymap::Keymap};

use crate::{StandardCommand, keymap::ModelessKeymap};

#[derive(Debug)]
pub struct ModelessHandler {
    keymap: ModelessKeymap,
}

impl ModelessHandler {
    pub fn new(keymap: ModelessKeymap) -> Self {
        Self { keymap }
    }
}

impl Bindings for ModelessHandler {
    type Command = StandardCommand;

    fn keymap(&self) -> Option<&Keymap<Self::Command>> {
        Some(&self.keymap.0)
    }

    fn execute(&mut self, cmd: Self::Command, buf: &mut Buffer) -> Flow {
        match cmd {
            StandardCommand::MoveCharLeft => buf.move_selection(-1, false),
            StandardCommand::MoveCharRight => buf.move_selection(1, false),
            StandardCommand::ExtendCharLeft => buf.move_selection(-1, true),
            StandardCommand::ExtendCharRight => buf.move_selection(1, true),
            StandardCommand::SelectAll => buf.select_all(),
        }
        Flow::Consume
    }
}
