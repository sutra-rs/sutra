use std::fmt::Debug;

use sutra_engine::Buffer;
use text_size::TextRange;
use zgui::{
    geom::{DevicePx, Point},
    prelude::*,
    reactive::RenderEffect,
};

use crate::{
    Model,
    bus::{handle_input, handle_keydown, handle_mousedown},
    cmd::Commands,
    deco::{Decorations, decorate},
    keymap::{Chord, Context, Keymap},
    lexeme::{Grammar, Line, Mark, to_lines},
};

style! { ZurichSheet =>
    ":scope {
        display: block;
        font-family: 'JetBrains Mono', ui-monospace, monospace;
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
        display: inline-block;
        position: relative;
    }
    :scope .bar::after {
        position: absolute;
        height: 100%;
        top: 0;
        left: 0;
        content: '';
        width: 1.25px;
        background-color: red;
    }
    :scope .selection {
        display: inline-block;
        background-color: rgb(0, 0, 255, 0.3);
    }
    "
}

const BUF_STR: &str = "  ";

#[component]
pub fn Zurich<T, C>(
    model: Model<T>,
    cmds: Commands<C>,
    #[prop(into)] keymap: RwSignal<Keymap>,
    #[prop(into)] context: RwSignal<C>,
    #[prop(into)] decos: Signal<Decorations<T>, LocalStorage>,
    #[prop(into, optional)] width: Option<String>,
    #[prop(into, optional)] height: Option<String>,
) -> impl IntoView
where
    T: Grammar + Debug,
    C: Context + 'static,
{
    install_stylesheet(ZurichSheet::CLASS, ZurichSheet::CSS);
    let flex = (width.is_some() || height.is_some()).then(|| "0 0 auto".to_owned());
    let lines_ref = NodeRef::new();
    let input_ref = NodeRef::new();
    let pending = RwSignal::new(Vec::<Chord>::new());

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
                        pending.update(|pending| {
                            context.with_untracked(|context| {
                                handle_keydown(buf, keymap, &cmds, context, pending, cx);
                            });
                        });
                    });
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
    let start = line.start as usize;
    view! {
        box(
            class = "line",
            node_ref = line_ref,
            on:pointer_down = move |cx| {
                input_ref.focus();
                let s = line_ref.scale();
                let p = Point::new(DevicePx(cx.position.x.0 * s), DevicePx(cx.position.y.0 * s));
                let offset = line_ref.text_position_at(p).map_or(0, |t| t.offset);
                let pos = start + offset;
                model.buf.update(|buf| {
                    handle_mousedown::<T>(buf, pos);
                });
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

fn row_key<T: Grammar>(line: &Line<T>) -> (u32, Vec<(String, String)>) {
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
        let block = (cursor.block(buffer.text()) as u32).into();
        let head = (cursor.head as u32).into();
        let anchor = (cursor.anchor as u32).into();
        println!("sels: head={head:?} block={block:?} anchor={anchor:?}");
        if anchor == block {
            all.add(TextRange::new(block, block), Mark::Bar);
        } else {
            all.add(TextRange::new(anchor, head), Mark::Selection);
        }
    }
    all
}
