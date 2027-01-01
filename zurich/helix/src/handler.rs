use zgui::prelude::*;
use zurich::{
    bus::{Event, Flow},
    chord::Chord,
};
use zurich_engine::Buffer;
use zurich_input::{Bindings, keymap::Step};

use crate::{HelixCommand, HelixMode, keymap::HelixKeymaps};

#[derive(Debug)]
pub struct HelixBindings {
    keymaps: Signal<HelixKeymaps>,
    mode: RwSignal<HelixMode>,
}

impl HelixBindings {
    pub fn new(keymaps: Signal<HelixKeymaps>, mode: RwSignal<HelixMode>) -> Self {
        Self { keymaps, mode }
    }
}

impl Bindings for HelixBindings {
    type Command = HelixCommand;

    fn step(&self, keys: &[Chord]) -> Step<Self::Command> {
        self.keymaps
            .with_untracked(|keymaps| match self.mode.get_untracked() {
                HelixMode::Normal => keymaps.normal.step(keys),
                HelixMode::Insert => keymaps.insert.step(keys),
                HelixMode::Select => keymaps.select.step(keys),
            })
    }

    fn execute(&mut self, cmd: Self::Command, buf: &mut Buffer) -> Flow {
        match cmd {
            HelixCommand::Insert => self.mode.set(HelixMode::Insert),
            HelixCommand::Select => self.mode.set(HelixMode::Select),
            HelixCommand::Normal => self.mode.set(HelixMode::Normal),
            HelixCommand::Delete => buf.delete(),
            HelixCommand::MoveCharLeft => buf.move_selection(-1, false),
            HelixCommand::MoveCharRight => buf.move_selection(1, false),
            HelixCommand::ExtendCharLeft => buf.move_selection(-1, true),
            HelixCommand::ExtendCharRight => buf.move_selection(1, true),
        }
        Flow::Consume
    }

    fn fallback(&mut self, event: Event<'_>, _buf: &mut Buffer) -> Flow {
        match (self.mode.get_untracked(), event) {
            (
                HelixMode::Normal | HelixMode::Select,
                Event::Key(_) | Event::Text(_) | Event::Compose(_) | Event::Delete(_),
            ) => Flow::Consume,
            _ => Flow::Pass,
        }
    }
}
