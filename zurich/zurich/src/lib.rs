pub mod bus;
pub mod chord;
pub mod deco;
pub mod ext;
pub mod input;

use std::fmt::Debug;

use zgui::{
    geom::{DevicePx, Point},
    prelude::*,
    reactive::RenderEffect,
    vocab::EditCause,
};
use zurich_engine::Buffer;

use crate::{
    bus::{Event, Flow},
    chord::Chord,
    deco::{Line, layout},
    ext::Extension,
};

const BUF_STR: &str = "  ";

#[derive(Default, Clone, Copy)]
pub struct Handle {
    pub(crate) input: NodeRef,
}

impl Handle {
    pub fn new() -> Self {
        Self {
            input: NodeRef::new(),
        }
    }

    pub fn focus(&self) {
        self.input.focus();
    }
}

#[component]
pub fn Zurich(
    buffer: RwSignal<Buffer>,
    ext: Extension,
    #[prop(into, optional)] width: Option<String>,
    #[prop(into, optional)] height: Option<String>,
    #[prop(into, optional)] font: Option<String>,
) -> impl IntoView {
    let handle = Handle::new();
    let handler = StoredValue::new_local(ext.handler);

    provide_context(handle);
    install_stylesheet(ZurichSheet::CLASS, ZurichSheet::CSS);

    let lines_ref = NodeRef::new();
    let input_ref = handle.input;
    let reset_field = move || {
        input_ref.set_value(BUF_STR);
        input_ref.set_selection(1..1);
    };
    let send = move |event: Event<'_>| {
        let mut flow = Flow::Pass;
        buffer.update(|buf| {
            handler.update_value(|handler| flow = handler.handle(event, buf));
        });
        flow
    };

    let init = RenderEffect::new(move |_| {
        if input_ref.get().is_some() {
            reset_field();
            input_ref.focus();
        }
    });
    let lines = move || {
        let buf = buffer.read();
        let decos = ext.decos.read();
        layout(&buf, &decos)
    };
    on_cleanup_local(move || drop(init));

    view! {
        box(
            class = ZurichSheet::CLASS,
            style:flex = (width.is_some() || height.is_some()).then(|| "0 0 auto".to_owned()),
            style:width = width,
            style:height = height,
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
                    send(event);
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
                    let flow = send(event);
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
                for line in lines, key = Line::clone {
                    {line_row(handle, line, send)}
                }
            }
            {ext.view}
        }
    }
}

fn line_row(
    handle: Handle,
    line: Line,
    send: impl Fn(Event<'_>) -> Flow + 'static,
) -> impl IntoView {
    let line_ref = NodeRef::new();
    view! {
        box(
            class = "line",
            node_ref = line_ref,
            on:pointer_down = move |cx| {
                handle.focus();
                let s = line_ref.scale();
                let p = Point::new(DevicePx(cx.position.x.0 * s), DevicePx(cx.position.y.0 * s));
                let offset = line_ref.text_position_at(p).map_or(0, |t| t.offset);
                let pos = line.start + offset;
                let event = Event::Press { at: pos };
                send(event);
            }
        ) {
            {
                line
                    .pieces
                    .into_iter()
                    .map(|piece| view! {
                        text(
                            class = piece.class,
                        ) {
                            {piece.text}
                        }
                    })
                    .collect::<Vec<_>>()
            }
        }
    }
}

style! { ZurichSheet =>
    ":scope {
        position: relative;
        display: block;
        font-family: ui-monospace, monospace;
        flex: 1 1 auto;
        align-self: stretch;
        min-width: 0;
        min-height: 0;
    }
    :scope .input {
        position: absolute;
        opacity: 0;
        pointer-events: none;
    }
    :scope .line {
        white-space: pre;
        min-height: 1.5em;
    }
    :scope .bar {
        padding: 0.09em 1px 0.09em 0;
        background-color: #4287f5;
        margin-right: -1px;
        animation: bar-blink 1s step-end infinite;
    }
    :scope .block {
        padding: 0.09em 0;
        background-color: rgb(89, 150, 255, 0.5);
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
