use sutra_engine::{Buffer, cursor::Cursor, ropey::Rope};
use zgui::{
    prelude::*,
    view::events::{Click, Input, KeyDown, PointerDown},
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
        EditCause::Insert(_) => {}
        EditCause::Undo => {}
        EditCause::Redo => {}
        _ => {}
    }
}

pub fn handle_keydown(buf: &mut Buffer, cx: &EventCx<'_, KeyDown>) {}

pub fn handle_mousedown<T: Grammar>(buf: &mut Buffer, pos: usize) {
    let selection = buf.selection_mut();
    selection.set(Cursor::new(pos, pos + 1));
}
