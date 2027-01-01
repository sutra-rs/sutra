pub mod compiler;
pub mod doc;
pub mod explorer;

use std::sync::Arc;

use sutra_config::Config;
use sutra_core::{Pane, Workspace, WorkspaceStoreFields};
use sutra_files::{Files, FilesSnapshot};
use sutra_typst::SharedResources;
use zgui::{prelude::*, reactive::Store, tokio::watch_signal};

use crate::{doc::DocumentProps, explorer::ExplorerProps};

pub type Ws = Store<sutra_core::Workspace>;
pub type Snapshot = ReadSignal<Arc<FilesSnapshot>>;

const SHEET: &str = css!(
    ":root { background: white; color: black }"
    ".app { height: 100%; }"
    ".main { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; }"
);

static JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

pub fn launch(config: Config, workspace: Workspace) -> Result<(), zgui::Error> {
    let ws = Store::new(workspace);
    let fonts = Fonts::system();
    fonts
        .register(Arc::new(JETBRAINS_MONO), Some("JetBrains Mono"))
        .expect("couldn't register jetbrains mono");

    app()
        .with_title("sutra")
        .with_size(720.0, 480.0)
        .with_stylesheet(SHEET)
        .with_fonts(fonts)
        .run(move || {
            let snapshot: Snapshot = watch_signal(ws.files().subscribe());
            let resources = SharedResources::global();
            provide_context(config.watch());
            provide_context(snapshot);
            provide_context(ws);
            provide_context(resources);
            view! { App() }
        })
}

#[component]
fn App() -> impl IntoView {
    let ws: Ws = expect_context();
    let active = Memo::new(move |_| ws.active_pane().get());

    view! {
        row(class = "app") {
            Explorer()
            box(class = "main") {
                {move || {
                    let pane = active.get().and_then(|id| {
                        ws.panes()
                            .with_untracked(|panes| panes.get(&id).cloned())
                    });
                    match pane {
                        Some(Pane::Doc(doc)) => AnyView::new(view! { Document(doc) }),
                        None => AnyView::new(view! { "nothing open" }),
                    }
                }}
            }
        }
    }
}

pub trait WorkspaceExt {
    fn files(&self) -> Arc<Files>;
}

impl WorkspaceExt for Ws {
    fn files(&self) -> Arc<Files> {
        self.read_untracked().files().clone()
    }
}
