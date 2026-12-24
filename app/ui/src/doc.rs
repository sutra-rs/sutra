use ropey::LineType;
use sutra_core::{Document, WorkspaceStoreFields};
use sutra_engine::Buffer;
use sutra_input::{
    Keyed, Mouse, Typing,
    helix::{Helix, HelixKeymaps},
};
use sutra_syntax::BufferGrammar;
use sutra_typst::Shared;
use sutra_zurich::{Model, bus::InputHandler, deco::Decorations, ui::ZurichProps};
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
    let handler = Keyed::new(Helix::new(HelixKeymaps::default()))
        .or(Mouse::new())
        .or(Typing::new())
        .mk();
    let model: Model<BufferGrammar> = Model::new(buffer, handler);
    let decos = Signal::derive_local(Decorations::default);
    let _compiled = watch_signal(out_rx);

    AnyView::new(view! {
        Zurich(model, decos, font="JetBrains Mono, ui-monospace, monospace")
    })
}
