use sutra_engine::{Buffer, cursor::Cursor, ropey::Rope};
use zgui::{
    prelude::*,
    view::events::{Input, KeyDown},
    vocab::{Deletion, EditCause},
};

use crate::lexeme::Grammar;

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
        EditCause::Undo => {},
        EditCause::Redo => {}
        _ => {}
    }
}

fn sanitize(s: &str) -> String {
    let mut chars = s.chars();
    chars.next();
    chars.next_back();
    chars.collect()
}

pub fn handle_keydown(buf: &mut Buffer, cx: &EventCx<'_, KeyDown>) {
    dbg!(&cx.key);
    match cx.key {
        Key::Named(NamedKey::Enter) => {
            cx.prevent_default();
            buf.break_line();
        }
        Key::Named(NamedKey::ArrowRight) => {
            cx.prevent_default();
            buf.selection_mut().advance(1);
        }
        Key::Named(NamedKey::ArrowLeft) => {
            cx.prevent_default();
            buf.selection_mut().advance(-1);
        }
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
            cx.prevent_default();
        }
        _ => {}
    }
}

pub fn handle_mousedown<T: Grammar>(buf: &mut Buffer, pos: usize) {
    let selection = buf.selection_mut();
    selection.set(Cursor::new(pos, pos + 1));
}
