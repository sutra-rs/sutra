use ropey::LineType;
use sutra_config::{EditingStyle, LiveConfig};
use sutra_core::Document;
use sutra_typst::Shared;
use zgui::{prelude::*, tokio::watch_signal};
use zurich::{
    ZurichProps,
    bus::{Flow, InputHandler},
    ext::{Compose, Extension},
};
use zurich_engine::Buffer;
use zurich_helix::helix;
use zurich_input::{Bindings, Keyed, keymap::Keymap};
use zurich_modeless::{modeless, search};

use crate::{
    Ws,
    compiler::{TypstSettings, start_compiler},
};

#[component]
#[allow(clippy::needless_pass_by_value)]
pub fn Document(doc: Document) -> impl IntoView {
    let ws: Ws = expect_context();
    let config: LiveConfig = expect_context();
    let shared: Shared = expect_context();

    let files = ws.read_untracked().files();
    let (compiler, out_rx) = start_compiler(
        shared.clone(),
        files.subscribe(),
        doc.file_id,
        TypstSettings {
            mode: doc.mode,
            width: 600,
            timezone: config.settings.get_untracked().timezone,
        },
    )
    .unwrap();
    provide_context(compiler);

    let Some(initial) = files.open(doc.file_id) else {
        return AnyView::new(view! { "can't open this file" });
    };
    let buffer = RwSignal::new(Buffer::from_rope(initial, LineType::Unicode));
    let keymaps = config.keymaps.get_untracked();
    let style = config.settings.with_untracked(|s| match s.style {
        EditingStyle::Standard => modeless(buffer)
            .overwrite(keymaps.standard)
            .with(search(buffer)),
        EditingStyle::Helix => helix(buffer).overwrite(keymaps.helix).build(),
    });
    let ext = style.with(sutra());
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
