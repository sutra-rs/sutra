use sutra_engine::{Buffer, ropey::Rope};
use zgui::{prelude::*, view::events::{Input, KeyDown}, vocab::EditCause};

pub struct Change {
    pub rope: Rope,
}

pub fn handle_input(buf: StoredValue<Buffer>, cx: &EventCx<'_, Input>) {
    cx.prevent_default();
    let Some(edit) = (**cx).kind.edit() else {
        return;
    };
    println!("edit: {edit:?}");
    match edit.cause {
        EditCause::Insert(t) => {
            println!("{t:?}")
        },
        EditCause::Undo => {
            println!("undo: {:?}", edit.change)
        },
        EditCause::Redo => {
            
        }
        _ => {}
    }
}

pub fn handle_keydown(buf: StoredValue<Buffer>, cx: &EventCx<'_, KeyDown>) {
    
}