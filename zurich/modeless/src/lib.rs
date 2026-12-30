mod handler;
mod search;

use zgui::prelude::*;
use zurich::{
    bus::InputHandler,
    ext::{Extension, bar_cursors},
    input::{Mouse, Typing},
};
use zurich_engine::Buffer;
use zurich_input::{Keyed, keymap, keymap::Keymap};

use crate::handler::ModelessHandler;
pub use crate::search::search;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardCommand {
    MoveCharLeft,
    MoveCharRight,
    ExtendCharLeft,
    ExtendCharRight,
    SelectAll,
}

#[derive(Debug, Default)]
pub struct ModelessKeymap(Keymap<StandardCommand>);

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
}

pub fn modeless(buf: RwSignal<Buffer>, keymap: ModelessKeymap) -> Extension {
    let handler = Keyed::new(ModelessHandler::new(keymap))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || buf.with(bar_cursors));
    search(buf).with((handler, decos))
}
