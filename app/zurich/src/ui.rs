use sutra_engine::Buffer;
use zgui::{
    prelude::*,
    reactive::{RenderEffect, Store},
};

use crate::{
    Model,
    bus::{handle_input, handle_keydown},
    lexeme::{Grammar, Line, to_lines},
};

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
    let lines = move || {
        let rope = model.rope();
        let mut grammar = model.grammar.write_value();
        let parsed = grammar.parse(&rope);
        to_lines::<T>(&parsed).into_iter().enumerate()
    };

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
                    model.buf.update(|buf| {
                        handle_input(buf, cx);
                    });
                    reset_field();
                },
                on:key_down = move |cx| {
                    model.buf.update(|buf| {
                        handle_keydown(buf, cx);
                    });
                },
            )
            box(
                node_ref = lines_ref,
                on:click = move |_| {
                    input_ref.focus();
                },
            ) {
                for line in lines, key = |(i,_)| *i {
                    box(class = "line") {
                        {
                            line.1
                                .pieces
                                .into_iter()
                                .map(|piece| view! { text { {piece.text} } })
                                .collect::<Vec<_>>()
                        }
                    }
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
