use zgui::prelude::*;
use zurich::{bus::Flow, chord::Chord};
use zurich_engine::Buffer;
use zurich_input::{Bindings, keymap::Step};

use crate::{StandardCommand, keymap::ModelessKeymap};

#[derive(Debug)]
pub struct ModelessHandler {
    keymap: Signal<ModelessKeymap>,
}

impl ModelessHandler {
    pub fn new(keymap: Signal<ModelessKeymap>) -> Self {
        Self { keymap }
    }
}

impl Bindings for ModelessHandler {
    type Command = StandardCommand;

    fn step(&self, keys: &[Chord]) -> Step<Self::Command> {
        self.keymap.with_untracked(|keymap| keymap.0.step(keys))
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
