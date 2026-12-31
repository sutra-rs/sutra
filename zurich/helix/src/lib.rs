use bon::builder;
use serde::{Deserialize, Serialize};

mod handler;
mod keymap;

use strum::{Display, EnumIs, EnumString};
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
    Select,
    Normal,
    Delete,
    MoveCharLeft,
    MoveCharRight,
    ExtendCharLeft,
    ExtendCharRight,
}

#[derive(
    Debug, Clone, Serialize, Deserialize, Default, EnumIs, EnumString, Display, PartialEq, Eq,
)]
pub enum HelixMode {
    #[default]
    Normal,
    Insert,
    Select,
}

#[builder(finish_fn = build, derive(Into))]
pub fn helix(
    #[builder(start_fn)] buffer: RwSignal<Buffer>,
    #[builder(field = HelixKeymaps::preset())] keymaps: HelixKeymaps,
    #[builder(default = RwSignal::new(HelixMode::default()))] mode: RwSignal<HelixMode>,
) -> Extension {
    let handler = Keyed::new(HelixBindings::new(keymaps, mode))
        .or(Mouse::new())
        .or(Typing::new());
    let decos = Signal::derive_local(move || {
        buffer.with(|buf| match mode.get() {
            HelixMode::Normal | HelixMode::Select => block_cursors(buf),
            HelixMode::Insert => bar_cursors(buf),
        })
    });
    (handler, decos).into()
}

impl<S: helix_builder::State> HelixBuilder<S> {
    pub fn keymaps(mut self, keymaps: HelixKeymaps) -> Self {
        self.keymaps = keymaps;
        self
    }

    pub fn overwrite(mut self, top: HelixKeymaps) -> Self {
        self.keymaps.overwrite(top);
        self
    }
}
