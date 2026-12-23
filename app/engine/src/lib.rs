#![feature(integer_cast_extras)]

use std::fmt::Display;

use ropey::{LineType, Rope, RopeSlice, iter::Lines};

mod cursor;
mod selection;
mod text;

pub use cursor::Cursor;
pub use selection::Selection;

pub extern crate ropey;

#[derive(Clone, Debug)]
pub struct Buffer {
    text: Rope,
    selection: Selection,
    line_type: LineType,
    rev: u64,
}

impl Buffer {
    pub fn new(text: &str, line_type: LineType) -> Self {
        Buffer {
            text: Rope::from_str(text),
            selection: Selection::default(),
            line_type,
            rev: 0,
        }
    }

    pub fn trim_line<'a>(&self, line: RopeSlice<'a>) -> RopeSlice<'a> {
        match line.trailing_line_break_idx(self.line_type) {
            Some(idx) => line.slice(..idx),
            None => line,
        }
    }

    pub fn lines(&self) -> Lines<'_> {
        self.text.lines(self.line_type)
    }

    pub fn num_lines(&self) -> usize {
        self.text.len_lines(self.line_type)
    }

    pub fn num_chars(&self) -> usize {
        self.text.chars().count()
    }

    pub fn content_equals(&self, t: &str) -> bool {
        self.text == t
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn selection_mut(&mut self) -> &mut Selection {
        &mut self.selection
    }

    pub fn append<T>(&mut self, text: &T)
    where
        T: ToString + ?Sized,
    {
        let string = text.to_string();
        let size = string.len().saturating_cast_signed();
        let rope = self.text.clone();
        self.change(|cursor| {
            let at = cursor.block(&rope);
            (at, at, Some(string.clone()))
        });
        self.selection_mut().advance(size);
    }

    pub fn select_all(&mut self) {
        let new_head = self.text.len() + 1;
        self.selection_mut().set(Cursor::new(0, new_head));
    }

    pub fn multicursor(&mut self) {
        let len = self.text.len();
    }

    pub fn above_primary(&mut self) {
        let line_pos = self.selection().primary().anchor();
    }

    pub fn delete_forwards(&mut self) {
        let rope = self.text().clone();
        self.change(|cursor| {
            let at = cursor.block(&rope);
            (at, at + 1, None)
        });
    }

    pub fn delete_backwards(&mut self) {
        let rope = self.text().clone();
        self.change(|cursor| {
            let at = cursor.block(&rope);
            (at.saturating_sub(1), at, None)
        });
        // todo remove
        self.selection_mut().advance(-1);
    }

    pub fn left(&mut self) {
        self.advance(-1);
        self.selection_mut().shrink_anchors();
    }

    pub fn expand_left(&mut self) {
        self.advance_head(-1);
    }

    pub fn right(&mut self) {
        let len = self.text.len();
        self.selection_mut().right_saturating(len);
    }

    pub fn expand_right(&mut self) {
        self.advance_head(1);
    }

    pub fn advance(&mut self, delta: isize) {
        let len = self.text.len();
        self.selection_mut().advance_saturating(delta, len);
    }

    pub fn advance_head(&mut self, delta: isize) {
        let len = self.text.len();
        self.selection_mut().advance_head_saturating(delta, len);
    }

    pub fn break_line(&mut self) {
        self.append("\n");
    }

    pub fn index_of(&self, line: usize, col: usize) -> usize {
        let offset = self.text.line_to_byte_idx(line, self.line_type);
        offset + col
    }

    pub fn num_words(&self) -> usize {
        let mut count = 0;
        let mut in_word = false;

        for chunk in self.text.chunks() {
            for c in chunk.chars() {
                if c.is_whitespace() {
                    in_word = false;
                } else if !in_word {
                    count += 1;
                    in_word = true;
                }
            }
        }
        count
    }

    pub fn from_rope(text: Rope, line_type: LineType) -> Self {
        Buffer {
            text,
            line_type,
            selection: Selection::default(),
            rev: 0,
        }
    }

    pub fn text(&self) -> &Rope {
        &self.text
    }

    pub fn rev(&self) -> u64 {
        self.rev
    }

    pub fn apply(&mut self, tx: &Transaction) {
        tx.changes.apply(&mut self.text);
        if let Some(selection) = &tx.selection {
            self.selection = selection.clone();
        }
        self.rev += 1;
    }

    pub fn change(&mut self, map: impl Fn(&Cursor) -> Change) {
        self.apply(&self.mk_change(map));
    }

    pub fn mk_change(&self, map: impl Fn(&Cursor) -> Change) -> Transaction {
        Transaction::change(&self.text, self.selection.cursors().iter().map(map))
    }
}

impl Display for Buffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Insert(String),
    Keep(usize),
    Delete(usize),
}

pub type Change = (usize, usize, Option<String>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    ops: Vec<Operation>,
}

impl Changes {
    pub fn apply(&self, content: &mut Rope) {
        let len = content.len();
        let mut pos = 0;
        for operation in &self.ops {
            match operation {
                Operation::Insert(str) => {
                    content.insert(pos, str);
                    pos += str.len();
                }
                Operation::Keep(u) => {
                    pos += u;
                }
                Operation::Delete(num) => {
                    if pos + num > len {
                        continue;
                    }
                    content.remove(pos..pos + num);
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    changes: Changes,
    selection: Option<Selection>,
}

impl Transaction {
    pub fn change(doc: &Rope, changes: impl Iterator<Item = Change>) -> Self {
        let len = doc.len();
        let mut ops = Vec::new();
        let mut pos = 0;
        for (from, to, replacement) in changes {
            if from > pos {
                ops.push(Operation::Keep(from - pos));
            }
            if to > from {
                ops.push(Operation::Delete(to - from));
            }
            if let Some(s) = replacement {
                ops.push(Operation::Insert(s));
            }
            pos = to;
        }
        if pos < len {
            ops.push(Operation::Keep(len - pos));
        }

        Transaction {
            changes: Changes { ops },
            selection: None,
        }
    }
}
