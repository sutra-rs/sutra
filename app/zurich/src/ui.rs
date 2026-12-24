use std::fmt::Debug;

use sutra_engine::{Buffer, Cursor};
use zgui::{
    geom::{DevicePx, Point},
    prelude::*,
    reactive::RenderEffect,
    vocab::EditCause,
};

use crate::{
    Model,
    bus::{Event, Flow},
    chords::Chord,
    deco::{Decorations, decorate},
    lexeme::{Grammar, Line, Mark, to_lines},
};

style! { ZurichSheet =>
    ":scope {
        display: block;
        font-family: ui-monospace, monospace;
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
    }
    :scope .bar {
        padding: 0.09em 1px 0.09em 0;
        background-color: #4287f5;
        margin-right: -1px;
        animation: bar-blink 1s step-end infinite;
    }
    :scope .selection {
        padding: 0.09em 0;
        background-color: rgb(89, 150, 247, 0.3);
    }
    @keyframes bar-blink {
        50% {
            background-color: transparent;
        }
    }
    "
}

const BUF_STR: &str = "  ";

#[component]
pub fn Zurich<T>(
    model: Model<T>,
    #[prop(into)] decos: Signal<Decorations<T>, LocalStorage>,
    #[prop(into, optional)] width: Option<String>,
    #[prop(into, optional)] height: Option<String>,
    #[prop(into, optional)] font: Option<String>,
) -> impl IntoView
where
    T: Grammar + Debug,
{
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
            input_ref.focus();
        }
    });
    let lines = move || {
        let buf = model.buf.read();
        let mut grammar = model.grammar.write_value();
        let parsed = grammar.parse(buf.text());
        let lines = to_lines::<T>(&parsed);
        let mut decorations = visible_decorations(&buf);
        let extras = decos.read();
        decorations.extend_clone(&extras);
        decorate(&lines, &decorations)
    };
    on_cleanup_local(move || drop(init));

    view! {
        box(
            class = ZurichSheet::CLASS,
            style:width = width,
            style:height = height,
            style:flex = flex,
            style:font-family = font,
        ) {
            field(
                class = "input",
                node_ref = input_ref,
                on:input = move |cx| {
                    cx.prevent_default();
                    let Some(edit) = (**cx).kind.edit() else {
                        return;
                    };
                    let text = &cx.value[edit.change.inserted.clone()];
                    let event = match edit.cause {
                        EditCause::Insert(_) if edit.composing => Event::Compose(text),
                        EditCause::Insert(_) => Event::Text(text),
                        EditCause::Delete(kind) => Event::Delete(kind),
                        _ => return reset_field(),
                    };
                    model.dispatch(event);
                    reset_field();
                },
                on:key_down = move |cx| {
                    if cx.key.is_modifier() {
                        return;
                    }
                    let chord = Chord {
                        code: cx.key_without_modifiers.clone(),
                        modifiers: cx.modifiers.held(),
                    };
                    let event = Event::Key(&chord);
                    let flow = model.handle(event);
                    if matches!(flow, Flow::Consume) {
                        cx.prevent_default();
                    }
                },
            )
            box(
                node_ref = lines_ref,
                on:click = move |_| {
                    input_ref.focus();
                },
            ) {
                for line in lines, key = |line: &Line<T>| row_key(line) {
                    {line_row(model, line, input_ref)}
                }
            }
        }
    }
}

fn line_row<T: Grammar + Debug>(
    model: Model<T>,
    line: Line<T>,
    input_ref: NodeRef,
) -> impl IntoView {
    let line_ref = NodeRef::new();
    view! {
        box(
            class = "line",
            node_ref = line_ref,
            on:pointer_down = move |cx| {
                input_ref.focus();
                let s = line_ref.scale();
                let p = Point::new(DevicePx(cx.position.x.0 * s), DevicePx(cx.position.y.0 * s));
                let offset = line_ref.text_position_at(p).map_or(0, |t| t.offset);
                let pos = line.start + offset;
                let event = Event::Press { at: pos };
                model.dispatch(event);
            }
        ) {
            {
                line
                    .pieces
                    .into_iter()
                    .map(|piece| view! {
                        text(
                            class = piece.class(),
                        ) {
                            {piece.text}
                        }
                    })
                    .collect::<Vec<_>>()
            }
        }
    }
}

fn row_key<T: Grammar>(line: &Line<T>) -> (usize, Vec<(String, String)>) {
    (
        line.start,
        line.pieces
            .iter()
            .map(|p| (p.text.clone(), p.class()))
            .collect(),
    )
}

pub fn visible_decorations<T: Grammar>(buffer: &Buffer) -> Decorations<T> {
    let sel = buffer.selection();
    let mut all = Decorations::default();
    for cursor in sel.cursors() {
        let block = cursor.block(buffer.text());
        if cursor.anchor() == block {
            all.add((block..block).into(), Mark::Bar);
        } else {
            all.add(Cursor::new(cursor.anchor(), block).range(), Mark::Selection);
        }
    }
    all
}
