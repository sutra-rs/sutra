use ropey::LineType;
use sutra_config::{EditingStyle, LiveConfig, SettingsStoreFields};
use sutra_core::Document;
use sutra_typst::Shared;
use zgui::{prelude::*, reactive::RenderEffect, tokio::watch_signal};
use zurich::{
    ZurichProps,
    bus::{Flow, InputHandler},
    chord::Chord,
    ext::{Compose, Extension},
};
use zurich_engine::Buffer;
use zurich_helix::helix;
use zurich_input::{
    Bindings, Keyed,
    keymap::{Keymap, Step},
};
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
            timezone: config.settings.timezone().get_untracked(),
        },
    )
    .unwrap();
    let timezone = config.settings.timezone();
    let sync_timezone = RenderEffect::new({
        let compiler = compiler.clone();
        move |_| timezone.with(|tz| compiler.set_timezone(tz))
    });
    on_cleanup_local(move || drop(sync_timezone));
    provide_context(compiler);

    let Some(initial) = files.open(doc.file_id) else {
        return AnyView::new(view! { "can't open this file" });
    };
    let buffer = RwSignal::new(Buffer::from_rope(initial, LineType::Unicode));
    let _compiled = watch_signal(out_rx);

    AnyView::new(view! {
        {move || {
            let ext = editing(&config.settings.style().get(), buffer, config).with(sutra());
            view! { Zurich(buffer, ext) }
        }}
    })
}

fn editing(style: &EditingStyle, buffer: RwSignal<Buffer>, config: LiveConfig) -> Extension {
    match style {
        EditingStyle::Standard => modeless(buffer)
            .keymap(config.keymaps.standard)
            .with(search(buffer)),
        EditingStyle::Helix => helix(buffer).keymaps(config.keymaps.helix).build(),
    }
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

    fn step(&self, keys: &[Chord]) -> Step<Self::Command> {
        self.keymap.step(keys)
    }

    fn execute(&mut self, _cmd: Self::Command, _buf: &mut Buffer) -> Flow {
        Flow::Pass
    }
}
