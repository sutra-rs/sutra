mod handler;

use zurich_engine::Buffer;
use zurich_input::{Keyed, keymap::Keymap};
use zurich::{
    bus::InputHandler,
    deco::Decorations,
    ext::bar_cursors,
    input::{Mouse, Typing},
};
use zgui::prelude::*;

use crate::handler::ModelessHandler;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardCommand {
    MoveCharLeft,
    MoveCharRight,
}

pub type ModelessKeymap = Keymap<StandardCommand>;

pub fn modeless(
    buf: RwSignal<Buffer>,
    keymap: ModelessKeymap,
) -> (impl InputHandler, Signal<Decorations, LocalStorage>) {
    let handler = Keyed::new(ModelessHandler::new(keymap))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || buf.with(bar_cursors));
    (handler, decos)
}
