use ropey::Rope;

use crate::{Cursor, text::step};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    cursors: Vec<Cursor>,
    primary_index: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            cursors: vec![Cursor::new(0, 1)],
            primary_index: 0,
        }
    }
}

impl Selection {
    pub fn primary(&self) -> Cursor {
        self.cursors[self.primary_index]
    }

    pub fn add(&mut self, cursor: Cursor) {
        self.cursors.push(cursor);
        self.primary_index = self.cursors.len() - 1;
    }

    pub fn set(&mut self, cursor: Cursor) {
        self.cursors.clear();
        self.add(cursor);
    }

    pub fn collapse(&mut self) {
        self.cursors.swap(0, self.primary_index);
        self.cursors.truncate(1);
        self.primary_index = 0;
    }

    pub fn cursors(&self) -> &[Cursor] {
        &self.cursors
    }

    pub fn move_by(&mut self, delta: isize, extend: bool, text: &Rope) {
        for cursor in &mut self.cursors {
            let block = step(text, cursor.block(text), delta);
            *cursor = if extend {
                cursor.extend_to(block, text)
            } else {
                Cursor::point(block, text)
            };
        }
    }
}
