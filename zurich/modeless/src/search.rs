use std::sync::LazyLock;

use zgui::{prelude::*, reactive::RenderEffect};
use zurich::{
    Handle,
    bus::Flow,
    deco::{Decorations, Style},
    ext::Extension,
};
use zurich_engine::Buffer;
use zurich_input::{Bindings, Keyed, keymap, keymap::Keymap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SearchCommand {
    Open,
    Close,
}

static KEYMAP: LazyLock<Keymap<SearchCommand>> = LazyLock::new(|| {
    keymap! {
        Ctrl+F = SearchCommand::Open,
        Escape = SearchCommand::Close,
    }
});

struct SearchBindings {
    open: RwSignal<bool>,
}

impl Bindings for SearchBindings {
    type Command = SearchCommand;

    fn keymap(&self) -> Option<&Keymap<Self::Command>> {
        Some(&KEYMAP)
    }

    fn execute(&mut self, cmd: Self::Command, _buf: &mut Buffer) -> Flow {
        let open = cmd == SearchCommand::Open;
        if self.open.get_untracked() == open {
            return Flow::Pass;
        }
        self.open.set(open);
        Flow::Consume
    }
}

pub fn search(buf: RwSignal<Buffer>) -> Extension {
    install_stylesheet("zurich-search-match", MATCH_CSS);
    let open = RwSignal::new(false);
    let query = RwSignal::new(String::new());

    let rev = Memo::new(move |_| buf.with(Buffer::rev));
    let matches = Memo::new(move |_| {
        rev.track();
        if !open.get() {
            return Vec::new();
        }
        query.with(|query| buf.with_untracked(|buf| buf.find(query)))
    });
    let decos = Signal::derive_local(move || {
        let mut decos = Decorations::default();
        matches.with(|matches| {
            for &range in matches {
                decos.add(range, Style::Other("search-match"));
            }
        });
        decos
    });
    let count = Signal::derive(move || matches.with(Vec::len));

    let handler = Keyed::new(SearchBindings { open });
    (handler, decos, view! { Search(open, query, count) }).into()
}

#[component]
fn Search(open: RwSignal<bool>, query: RwSignal<String>, count: Signal<usize>) -> impl IntoView {
    install_stylesheet(SearchSheet::CLASS, SearchSheet::CSS);
    view! {
        if move || open.get() {
            {search_box(open, query, count)}
        }
    }
}

fn search_box(
    open: RwSignal<bool>,
    query: RwSignal<String>,
    count: Signal<usize>,
) -> impl IntoView {
    let editor: Handle = expect_context();
    let input_ref = NodeRef::new();
    let init = RenderEffect::new(move |_| {
        if input_ref.get().is_some() {
            let text = query.get_untracked();
            input_ref.set_value(&text);
            input_ref.set_selection(0..text.len());
            input_ref.focus();
        }
    });
    on_cleanup_local(move || drop(init));

    let close = move || {
        open.set(false);
        editor.focus();
    };
    let status = move || match count.get() {
        _ if query.with(String::is_empty) => "Find".to_owned(),
        0 => "No results".to_owned(),
        1 => "1 match".to_owned(),
        n => format!("{n} matches"),
    };

    view! {
        row(class = SearchSheet::CLASS) {
            field(
                class = "query",
                node_ref = input_ref,
                tabindex = Focus::Sequential,
                on:input = move |cx| query.set(cx.value.to_string()),
                on:key_down = move |cx| {
                    if cx.key == Key::Named(NamedKey::Escape) {
                        cx.prevent_default();
                        close();
                    }
                },
            )
            text(class = "muted") { {status} }
            control(class = "muted", on:click = move |_| close()) { "×" }
        }
    }
}

const MATCH_CSS: &str = ".search-match { padding: 0.09em 0; background-color: #ffe58f; }";

style! { SearchSheet =>
    ":scope {
        position: absolute;
        top: 12px;
        right: 12px;
        width: 280px;
        gap: 8px;
        padding: 6px 12px;
        background: #ffffff;
        border: 1px solid #e2e2e0;
        border-radius: 10px;
        box-shadow: 0 6px 20px rgb(0, 0, 0, 0.1);
        font: 13px sans-serif;
        color: #2c2c2a;
    }
    :scope .query {
        flex: 1;
        min-width: 0;
        white-space: nowrap;
        overflow: hidden;
    }
    :scope .muted { color: #8a8a87; }
    "
}
