use sutra_engine::{Buffer, cursor::Cursor, ropey::Rope};
use zgui::{
    prelude::*,
    view::events::{Input, KeyDown},
    vocab::{Deletion, EditCause},
};

use crate::{
    cmd::Commands,
    keymap::{Chord, Context, Keymap, Step},
    lexeme::Grammar,
};

pub struct Change {
    pub rope: Rope,
}

pub fn handle_input(buf: &mut Buffer, cx: &EventCx<'_, Input>) {
    cx.prevent_default();
    let Some(edit) = (**cx).kind.edit() else {
        return;
    };
    match edit.cause {
        EditCause::Insert(_) => {
            let txt = sanitize(&cx.value);
            buf.append(&txt);
        }
        EditCause::Delete(Deletion::Forward) => buf.delete_forwards(),
        EditCause::Delete(Deletion::Backward) => buf.delete_backwards(),
        _ => {}
    }
}

fn sanitize(s: &str) -> String {
    let mut chars = s.chars();
    chars.next();
    chars.next_back();
    chars.collect()
}

pub fn handle_keydown<State: Clone + Context>(
    buf: &mut Buffer,
    keymap: RwSignal<Keymap>,
    cmds: &Commands<State>,
    state: &State,
    pending: &mut Vec<Chord>,
    cx: &EventCx<'_, KeyDown>,
) {
    if cx.key.is_modifier() {
        return;
    }
    pending.push(Chord {
        code: cx.key_without_modifiers.clone(),
        modifiers: cx.modifiers.held(),
    });
    match keymap.read().step(pending, state) {
        Step::Run(name) => {
            cx.prevent_default();
            pending.clear();
            if let Some(handler) = cmds.get(name) {
                handler(state.clone(), buf);
            }
        }
        Step::Wait => cx.prevent_default(),
        Step::Miss if pending.len() > 1 => {
            cx.prevent_default();
            pending.clear();
        }
        Step::Miss => {
            pending.clear();
            handle_unbound(cx);
        }
    }
}

fn handle_unbound(cx: &EventCx<'_, KeyDown>) {
    if let Key::Named(
            NamedKey::Enter
            | NamedKey::ArrowRight
            | NamedKey::ArrowLeft
            | NamedKey::ArrowUp
            | NamedKey::ArrowDown,
        ) = cx.key {
        cx.prevent_default();
    }
}

pub fn handle_mousedown<T: Grammar>(buf: &mut Buffer, pos: usize) {
    let selection = buf.selection_mut();
    selection.set(Cursor::new(pos, pos + 1));
}
