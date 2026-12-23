use ropey::LineType;
use sutra_core::{Document, WorkspaceStoreFields};
use sutra_engine::Buffer;
use sutra_syntax::BufferGrammar;
use sutra_typst::Shared;
use sutra_zurich::{
    Model,
    cmd::Commands,
    deco::Decorations,
    keymap::{Context, Keymap},
    toml::Value,
    ui::ZurichProps,
};
use zgui::{prelude::*, tokio::watch_signal};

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
    let mut model: Model<BufferGrammar> = Model::new(buffer);
    let context = RwSignal::new(DocContext {});
    let cmds = Commands::default();
    let keymap = RwSignal::new(Keymap::default());
    model.on_change(move |change| {
        files.update(|s| s.set_buffer(doc.file_id, change.rope.clone()));
    });
    let decos = Signal::derive_local(Decorations::default);
    let _compiled = watch_signal(out_rx);

    AnyView::new(view! {
        Zurich(model, context, cmds, keymap, decos, font="JetBrains Mono, ui-monospace, monospace")
    })
}

#[derive(Clone, Copy)]
pub struct DocContext {}

impl Context for DocContext {
    fn get(&self, _name: &str) -> Option<Value> {
        None
    }
}
