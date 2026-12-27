use serde::{Deserialize, Serialize};

mod handler;
mod keymap;

use sutra_engine::Buffer;
use sutra_input::Keyed;
use sutra_zurich::{
    bus::InputHandler,
    deco::Decorations,
    ext::{bar_cursors, block_cursors},
    input::{Mouse, Typing},
};
use zgui::prelude::*;

pub use crate::keymap::HelixKeymaps;
pub use handler::HelixHandler;

#[derive(Debug, PartialEq, Eq, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelixCommand {
    Insert,
    Normal,
    Delete,
    MoveCharLeft,
    MoveCharRight,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub enum HelixMode {
    #[default]
    Normal,
    Insert,
}

pub fn helix(
    buf: RwSignal<Buffer>,
    keymaps: HelixKeymaps,
) -> (impl InputHandler, Signal<Decorations, LocalStorage>) {
    let mode = RwSignal::new(HelixMode::default());
    let handler = Keyed::new(HelixHandler::new(keymaps, mode))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || {
        buf.with(|buf| match mode.get() {
            HelixMode::Normal => block_cursors(buf),
            HelixMode::Insert => bar_cursors(buf),
        })
    });
    (handler, decos)
}
