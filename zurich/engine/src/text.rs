use ropey::Rope;
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

pub trait Pos {
    fn step(&self, text: &Rope, delta: isize) -> usize;
    fn next(&self, text: &Rope) -> usize;
    fn prev(&self, text: &Rope) -> usize;
}

impl Pos for usize {
    fn next(&self, text: &Rope) -> usize {
        next(text, *self)
    }

    fn prev(&self, text: &Rope) -> usize {
        prev(text, *self)
    }

    fn step(&self, text: &Rope, delta: isize) -> usize {
        step(text, *self, delta)
    }
}

pub fn step(text: &Rope, mut pos: usize, delta: isize) -> usize {
    for _ in 0..delta.unsigned_abs() {
        let new = if delta > 0 {
            next(text, pos)
        } else {
            prev(text, pos)
        };
        if new == pos {
            break;
        }
        pos = new;
    }
    pos
}

pub fn next(text: &Rope, pos: usize) -> usize {
    if pos >= text.len() {
        return text.len();
    }
    let pos = text.floor_char_boundary(pos);
    let mut cursor = GraphemeCursor::new(pos, text.len(), true);
    let (mut chunk, mut start) = text.chunk(pos);
    loop {
        match cursor.next_boundary(chunk, start) {
            Ok(found) => return found.unwrap_or(text.len()),
            Err(GraphemeIncomplete::NextChunk) => {
                (chunk, start) = text.chunk(start + chunk.len());
            }
            Err(GraphemeIncomplete::PreContext(end)) => add_context(text, &mut cursor, end),
            Err(e) => unreachable!("{e:?}"),
        }
    }
}

pub fn prev(text: &Rope, pos: usize) -> usize {
    let pos = text.ceil_char_boundary(pos.min(text.len()));
    let mut cursor = GraphemeCursor::new(pos, text.len(), true);
    let (mut chunk, mut start) = text.chunk(pos);
    loop {
        match cursor.prev_boundary(chunk, start) {
            Ok(found) => return found.unwrap_or(0),
            Err(GraphemeIncomplete::PrevChunk) => {
                (chunk, start) = text.chunk(start - 1);
            }
            Err(GraphemeIncomplete::PreContext(end)) => add_context(text, &mut cursor, end),
            Err(e) => unreachable!("{e:?}"),
        }
    }
}

fn add_context(text: &Rope, cursor: &mut GraphemeCursor, end: usize) {
    let (chunk, start) = text.chunk(end - 1);
    cursor.provide_context(&chunk[..end - start], start);
}
