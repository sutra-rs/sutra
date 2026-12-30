use std::{fmt::Display, range::Range};

use regex_cursor::{Input, RopeyCursor, engines::meta::Regex};
use ropey::{LineType, Rope, RopeSlice, iter::Lines};

mod cursor;
mod selection;
mod text;

pub use cursor::Cursor;
pub use selection::Selection;

use crate::text::Pos;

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

    pub fn insert<T>(&mut self, text: &T)
    where
        T: ToString + ?Sized,
    {
        let string = text.to_string();
        let rope = self.text.clone();
        self.change(|cursor| {
            let span = cursor.span(&rope);
            (span.start, span.end, Some(string.clone()))
        });
    }

    pub fn delete(&mut self) {
        self.change(|cursor| (cursor.anchor(), cursor.head(), None));
    }

    pub fn select_all(&mut self) {
        let new_head = self.text.len() + 1;
        self.selection_mut().set(Cursor::new(0, new_head));
    }

    pub fn delete_forwards(&mut self) {
        let rope = self.text().clone();
        self.change(|cursor| {
            let span = cursor.span(&rope);
            if span.is_empty() {
                (span.start, span.start.next(&rope), None)
            } else {
                (span.start, span.end, None)
            }
        });
    }

    pub fn delete_backwards(&mut self) {
        let rope = self.text().clone();
        self.change(|cursor| {
            let span = cursor.span(&rope);
            if span.is_empty() {
                (span.start.prev(&rope), span.start, None)
            } else {
                (span.start, span.end, None)
            }
        });
    }

    pub fn break_line(&mut self) {
        self.insert("\n");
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
        let ro_txt = self.text().clone();
        self.selection_mut().move_to(&tx.blocks, &ro_txt);
        self.rev += 1;
    }

    pub fn change(&mut self, map: impl Fn(&Cursor) -> Change) {
        self.apply(&self.mk_change(map));
    }

    pub fn mk_change(&self, map: impl Fn(&Cursor) -> Change) -> Transaction {
        Transaction::change(&self.text, self.selection.cursors().iter().map(map))
    }

    pub fn move_selection(&mut self, delta: isize, extend: bool) {
        let text = self.text().clone();
        self.selection_mut().move_by(delta, extend, &text);
    }

    pub fn find(&self, re: &Regex) -> Vec<Range<usize>> {
        let input = Input::new(RopeyCursor::new(self.text.slice(..)));
        re.find_iter(input)
            .map(|m| (m.start()..m.end()).into())
            .collect()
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
    blocks: Vec<usize>,
}

impl Transaction {
    pub fn change(doc: &Rope, changes: impl Iterator<Item = Change>) -> Self {
        let len = doc.len();
        let mut ops = Vec::new();
        let mut pos = 0; // old pos
        let mut out = 0; // new pos
        let mut blocks = vec![];
        for (from, to, replacement) in changes {
            // if the change starts after the current position, keep that offset
            if from > pos {
                out += from - pos;
                ops.push(Operation::Keep(from - pos));
            }
            // if the change has length > 0, delete what changes
            if to > from {
                ops.push(Operation::Delete(to - from));
            }
            // insert the change
            if let Some(s) = replacement {
                out += s.len();
                ops.push(Operation::Insert(s));
            }
            pos = to;
            blocks.push(out);
        }
        if pos < len {
            ops.push(Operation::Keep(len - pos));
        }

        Transaction {
            changes: Changes { ops },
            blocks,
        }
    }
}
