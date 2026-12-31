use ropey::LineType;
use sutra_config::EditingStyle;
use sutra_core::{Document, WorkspaceStoreFields};
use sutra_typst::Shared;
use zgui::{prelude::*, tokio::watch_signal};
use zurich::{
    ZurichProps,
    bus::{Flow, InputHandler},
    ext::Extension,
};
use zurich_engine::Buffer;
use zurich_helix::{HelixKeymaps, helix};
use zurich_input::{Bindings, Keyed, keymap::Keymap};
use zurich_modeless::{ModelessKeymap, modeless};

use crate::{
    Ws,
    compiler::{FilesCtx, TypstSettings, start_compiler},
};

#[component]
#[allow(clippy::needless_pass_by_value)]
pub fn Document(doc: Document) -> impl IntoView {
    let ws: Ws = expect_context();
    let FilesCtx { files, .. } = expect_context();
    let shared: Shared = expect_context();

    let (compiler, out_rx) = start_compiler(
        shared.clone(),
        files.subscribe(),
        doc.file_id,
        TypstSettings {
            mode: doc.mode,
            width: 600,
            timezone: ws.settings().get_untracked().timezone,
        },
    )
    .unwrap();
    provide_context(compiler);

    let Some(initial) = files.open(doc.file_id) else {
        return AnyView::new(view! { "can't open this file" });
    };
    let buffer = RwSignal::new(Buffer::from_rope(initial, LineType::Unicode));
    let preset = if ws.settings().get().style == EditingStyle::Standard {
        modeless(buffer, ModelessKeymap::preset())
    } else {
        helix(buffer, HelixKeymaps::preset())
    };
    let ext = sutra().with(preset);
    let _compiled = watch_signal(out_rx);

    AnyView::new(view! {
        Zurich(buffer, ext)
    })
}

pub fn sutra() -> Extension {
    Extension::from_handler(Keyed::new(SutraBindings::default()).mk())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SutraCommand {}

#[derive(Default)]
pub struct SutraBindings {
    keymap: Keymap<SutraCommand>,
}

impl SutraBindings {
    pub fn new(keymap: Keymap<SutraCommand>) -> Self {
        Self { keymap }
    }
}

impl Bindings for SutraBindings {
    type Command = SutraCommand;

    fn keymap(&self) -> Option<&Keymap<Self::Command>> {
        Some(&self.keymap)
    }

    fn execute(&mut self, _cmd: Self::Command, _buf: &mut Buffer) -> Flow {
        Flow::Pass
    }
}
