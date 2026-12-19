use sutra_engine::{Buffer, cursor::Cursor, ropey::Rope};
use zgui::{
    prelude::*,
    view::events::{Input, KeyDown},
    vocab::EditCause,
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
            dbg!(&txt);
            let rope = buf.text().clone();
            buf.change(|cursor| {
                let at = cursor.block(&rope);
                (at, at, Some(txt.clone()))
            });
            buf.selection_mut().advance(txt.len() as isize);
        }
        EditCause::Delete(_) => {
            let rope = buf.text().clone();
            buf.change(|cursor| {
                let at = cursor.block(&rope);
                (at.saturating_sub(1), at, None)
            });
            buf.selection_mut().advance(-1);
        }
        EditCause::Undo => {}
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
            let rope = buf.text().clone();
            buf.change(|cursor| {
                let at = cursor.block(&rope);
                (at, at, Some("\n".to_string()))
            });
            buf.selection_mut().advance(1);
        },
        Key::Named(NamedKey::ArrowRight) => {
            cx.prevent_default();
            buf.selection_mut().advance(1);
        },
        Key::Named(NamedKey::ArrowLeft) => {
            cx.prevent_default();
            buf.selection_mut().advance(-1);
        }
        Key::Named(NamedKey::ArrowUp) => {
            cx.prevent_default();
        }
        Key::Named(NamedKey::ArrowDown) => {
            cx.prevent_default();
        }
        _ => {
        }
    }
}

pub fn handle_mousedown<T: Grammar>(buf: &mut Buffer, pos: usize) {
    let selection = buf.selection_mut();
    selection.set(Cursor::new(pos, pos + 1));
}
