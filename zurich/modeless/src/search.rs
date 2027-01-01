use std::{range::Range, sync::LazyLock};

use bon::builder;
use regex_cursor::{engines::meta::Regex, regex_automata::util::syntax::Config};
use zgui::{prelude::*, reactive::RenderEffect};
use zurich::{
    Handle,
    bus::Flow,
    chord::Chord,
    deco::{Decorations, Style},
    ext::Extension,
};
use zurich_engine::Buffer;
use zurich_input::{
    Bindings, Keyed, keymap,
    keymap::{Keymap, Step},
};

type Matches = Memo<Option<Vec<Range<usize>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SearchCommand {
    Open,
    Next,
    Replace,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchMode {
    Open,
    Replace,
    #[default]
    Off,
}

static KEYMAP: LazyLock<Keymap<SearchCommand>> = LazyLock::new(|| {
    keymap! {
        Mod+F = SearchCommand::Open,
        Mod+R = SearchCommand::Replace,
        Enter = SearchCommand::Next,
        Escape = SearchCommand::Close,
    }
});

struct SearchBindings {
    mode: RwSignal<SearchMode>,
    current: RwSignal<usize>,
}

impl Bindings for SearchBindings {
    type Command = SearchCommand;

    fn step(&self, keys: &[Chord]) -> Step<Self::Command> {
        KEYMAP.step(keys)
    }

    fn execute(&mut self, cmd: Self::Command, _buf: &mut Buffer) -> Flow {
        let current = self.mode.get_untracked();
        let new = match cmd {
            SearchCommand::Open => SearchMode::Open,
            SearchCommand::Replace => SearchMode::Replace,
            SearchCommand::Close => SearchMode::Off,
            SearchCommand::Next if current == SearchMode::Off => return Flow::Pass,
            SearchCommand::Next => {
                self.current.set(self.current.get_untracked() + 1);
                return Flow::Consume;
            }
        };
        if current == new {
            Flow::Pass
        } else {
            self.mode.set(new);
            Flow::Consume
        }
    }
}

#[builder(finish_fn = build, derive(Into))]
pub fn search(
    #[builder(start_fn)] buffer: RwSignal<Buffer>,
    #[builder(default = RwSignal::new(SearchMode::default()))] mode: RwSignal<SearchMode>,
    #[builder(default)] query: RwSignal<String>,
    #[builder(default)] case_sensitive: RwSignal<bool>,
    #[builder(default)] regex: RwSignal<bool>,
    #[builder(default)] current: RwSignal<usize>,
) -> Extension {
    install_stylesheet("zurich-search-match", MATCH_CSS);

    let rev: Memo<u64> = Memo::new(move |_| buffer.with(Buffer::rev));
    let re = Memo::new_with_compare(
        move |_| {
            let syntax = Config::new()
                .case_insensitive(!case_sensitive.get())
                .multi_line(true)
                .dot_matches_new_line(false)
                .unicode(true);
            let pattern = if regex.get() {
                query.get()
            } else {
                query.with(|query| regex_syntax::escape(query))
            };
            Regex::builder().syntax(syntax).build(&pattern).ok()
        },
        |_, _| true,
    );
    let invalid = Signal::derive(move || re.with(Option::is_none));
    let matches: Matches = Memo::new(move |_| {
        rev.track();
        if mode.get() == SearchMode::Off {
            return None;
        }
        if query.with(String::is_empty) {
            return Some(Vec::new());
        }
        let re = re.get()?;
        buffer.with_untracked(|buf| Some(buf.find(&re)))
    });
    let decos = Signal::derive_local(move || {
        let mut decos = Decorations::default();
        matches.with(|matches| {
            let Some(matches) = matches else {
                return;
            };
            for (i, &range) in matches.iter().enumerate() {
                decos.add(range, Style::Other("search-match"));
                if current.get() % matches.len() == i {
                    decos.add(range, Style::Other("current"));
                }
            }
        });
        decos
    });
    let count = Signal::derive(move || matches.with(|m| m.as_ref().map_or(0, Vec::len)));

    let handler = Keyed::new(SearchBindings { mode, current });
    (
        handler,
        decos,
        view! { Search(mode, query, case_sensitive, regex, count, invalid) },
    )
        .into()
}

#[component]
fn Search(
    mode: RwSignal<SearchMode>,
    query: RwSignal<String>,
    case_sensitive: RwSignal<bool>,
    regex: RwSignal<bool>,
    count: Signal<usize>,
    invalid: Signal<bool>,
) -> impl IntoView {
    install_stylesheet(SearchSheet::CLASS, SearchSheet::CSS);
    view! {
        if move || mode.get() != SearchMode::Off {
            {search_box(mode, query, case_sensitive, regex, count, invalid)}
        }
    }
}

fn search_box(
    mode: RwSignal<SearchMode>,
    query: RwSignal<String>,
    case_sensitive: RwSignal<bool>,
    regex: RwSignal<bool>,
    count: Signal<usize>,
    invalid: Signal<bool>,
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
        mode.set(SearchMode::Off);
        editor.focus();
    };
    let status = move || match count.get() {
        _ if query.with(String::is_empty) => "Find".to_owned(),
        _ if invalid.get() => String::new(),
        0 => "No results".to_owned(),
        1 => "1 match".to_owned(),
        n => format!("{n} matches"),
    };

    view! {
        row(class = SearchSheet::CLASS, class:invalid = move || invalid.get()) {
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
            {toggle("Aa", case_sensitive)}
            {toggle(".*", regex)}
            control(class = "muted", on:click = move |_| close()) { "×" }
        }
    }
}

fn toggle(label: &'static str, value: RwSignal<bool>) -> impl IntoView {
    view! {
        control(
            class = "toggle",
            class:on = move || value.get(),
            on:click = move |_| value.update(|v| *v = !*v),
        ) { {label} }
    }
}

const MATCH_CSS: &str = "
.search-match { padding: 0.09em 0; background-color: #ffe58f; }
.search-match.current { background-color: #fc9d03; }
";

style! { SearchSheet =>
    ":scope {
        position: absolute;
        top: 12px;
        right: 12px;
        width: 320px;
        gap: 8px;
        padding: 6px 12px;
        background: #ffffff;
        border: 1px solid #e2e2e0;
        border-radius: 10px;
        box-shadow: 0 6px 20px rgb(0, 0, 0, 0.1);
        font: 13px sans-serif;
        color: #2c2c2a;
    }
    :scope.invalid { background: #fdecec; border-color: #e5484d; }
    :scope .query {
        flex: 1;
        min-width: 0;
        white-space: nowrap;
        overflow: hidden;
    }
    :scope .muted { color: #8a8a87; }
    :scope .toggle { padding: 1px 5px; border-radius: 5px; color: #8a8a87; }
    :scope .toggle:hover { background: #f0f0ee; }
    :scope .toggle.on { background: #e3edfd; color: #1f5fbf; }
    "
}
