mod handler;
mod keymap;
mod search;

use bon::builder;
use serde::{Deserialize, Serialize};
use zgui::prelude::*;
use zurich::{
    bus::InputHandler,
    ext::{Extension, bar_cursors},
    input::{Mouse, Typing},
};
use zurich_engine::Buffer;
use zurich_input::Keyed;

use crate::handler::ModelessHandler;
pub use crate::{
    keymap::ModelessKeymap,
    search::{SearchMode, search},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StandardCommand {
    MoveCharLeft,
    MoveCharRight,
    ExtendCharLeft,
    ExtendCharRight,
    SelectAll,
}

#[builder(finish_fn = build, derive(Into))]
pub fn modeless(
    #[builder(start_fn)] buffer: RwSignal<Buffer>,
    #[builder(field = ModelessKeymap::preset())] keymap: ModelessKeymap,
) -> Extension {
    let handler = Keyed::new(ModelessHandler::new(keymap))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || buffer.with(bar_cursors));
    (handler, decos).into()
}

impl<S: modeless_builder::State> ModelessBuilder<S> {
    pub fn keymap(mut self, keymap: ModelessKeymap) -> Self {
        self.keymap = keymap;
        self
    }

    pub fn overwrite(mut self, top: ModelessKeymap) -> Self {
        self.keymap.overwrite(top);
        self
    }
}
