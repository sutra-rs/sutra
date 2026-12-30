use serde::{Deserialize, Serialize};

mod handler;
mod keymap;

use zgui::prelude::*;
use zurich::{
    bus::InputHandler,
    ext::{Extension, bar_cursors, block_cursors},
    input::{Mouse, Typing},
};
use zurich_engine::Buffer;
use zurich_input::Keyed;

pub use crate::keymap::HelixKeymaps;
pub use handler::HelixBindings;

#[derive(Debug, PartialEq, Eq, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelixCommand {
    Insert,
    Normal,
    Delete,
    MoveCharLeft,
    MoveCharRight,
    ExtendCharLeft,
    ExtendCharRight,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub enum HelixMode {
    #[default]
    Normal,
    Insert,
}

pub fn helix(buf: RwSignal<Buffer>, keymaps: HelixKeymaps) -> Extension {
    let mode = RwSignal::new(HelixMode::default());
    let handler = Keyed::new(HelixBindings::new(keymaps, mode))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || {
        buf.with(|buf| match mode.get() {
            HelixMode::Normal => block_cursors(buf),
            HelixMode::Insert => bar_cursors(buf),
        })
    });
    (handler, decos).into()
}
