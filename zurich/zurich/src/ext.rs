use zurich_engine::{Buffer, Cursor};
use crate::deco::{Decorations, Style};

pub fn bar_cursors(buf: &Buffer) -> Decorations {
    let mut all = Decorations::default();
    for cursor in buf.selection().cursors() {
        let block = cursor.block(buf.text());
        if cursor.anchor() == block {
            all.add((block..block).into(), Style::Bar);
        } else {
            all.add(
                Cursor::new(cursor.anchor(), block).range(),
                Style::Selection,
            );
        }
    }
    all
}

pub fn block_cursors(buf: &Buffer) -> Decorations {
    let mut all = Decorations::default();
    for cursor in buf.selection().cursors() {
        let block = Cursor::point(cursor.block(buf.text()), buf.text()).range();
        if cursor.range() != block {
            all.add(cursor.range(), Style::Selection);
        }
        all.add(block, Style::Block);
    }
    all
}
