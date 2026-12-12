use sutra_engine::Buffer;
use zgui::{prelude::*, reactive::RenderEffect};

use crate::{Model, bus::{handle_input, handle_keydown}, lexeme::Grammar};

style! { ZurichSheet =>
    ":scope {
        display: block;
        flex: 1 1 auto;
        align-self: stretch;
        min-width: 0;
        min-height: 0;
    }"
    ":scope .input {
        position: absolute;
        opacity: 0;
        pointer-events: none;
    }"
    ":scope .line {
        white-space: pre;
        min-height: 1.5em;
    }"
}

const BUF_STR: &str = "  ";

#[component]
pub fn Zurich<T: Grammar>(
    model: Model<T>,
    #[prop(into, optional)] width: Option<String>,
    #[prop(into, optional)] height: Option<String>,
) -> impl IntoView {
    install_stylesheet(ZurichSheet::CLASS, ZurichSheet::CSS);
    let flex = (width.is_some() || height.is_some()).then(|| "0 0 auto".to_owned());
    let lines_ref = NodeRef::new();
    let input_ref = NodeRef::new();

    let reset_field = move || {
        input_ref.set_value(BUF_STR);
        input_ref.set_selection(1..1);
    };

    let init = RenderEffect::new(move |_| {
        if input_ref.get().is_some() {
            reset_field();
        }
    });
    on_cleanup_local(move || drop(init));

    view! {
        box(
            class = ZurichSheet::CLASS,
            style:width = width,
            style:height = height,
            style:flex = flex,
        ) {
            field(
                class = "input",
                node_ref = input_ref,
                on:input = move |cx| {
                    handle_input(model.buf, cx);
                    reset_field();
                },
                on:key_down = move |cx| {
                    handle_keydown(model.buf, cx);
                },
            )
            box(
                node_ref = lines_ref,
                on:click = move |_| {
                    input_ref.focus();
                },
            ) {
                for line in move || model.with_text(lines), key = |line: &(usize, String)| line.clone() {
                    box(class = "line") { {line.1} }
                }
            }
        }
    }
}

fn lines(buffer: &Buffer) -> Vec<(usize, String)> {
    buffer
        .lines()
        .map(|line| buffer.trim_line(line).to_string())
        .enumerate()
        .collect()
}
