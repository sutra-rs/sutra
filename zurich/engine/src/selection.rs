use ropey::Rope;

use crate::{Cursor, text::Pos};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    cursors: Vec<Cursor>,
    primary_index: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self::new(vec![Cursor::new(0, 1)], 0)
    }
}

impl Selection {
    pub fn new(cursors: Vec<Cursor>, primary_index: usize) -> Self {
        assert!(
            cursors.len() > primary_index,
            "primary index not in cursors"
        );
        Selection {
            cursors,
            primary_index,
        }
    }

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
            let block = cursor.block(text).step(text, delta);
            *cursor = if extend {
                cursor.extend_to(block, text)
            } else {
                Cursor::point(block, text)
            };
        }
    }

    pub fn move_to(&mut self, blocks: &[usize], text: &Rope) {
        assert_eq!(blocks.len(), self.cursors.len(), "one block per cursor");
        for (cursor, &block) in self.cursors.iter_mut().zip(blocks) {
            *cursor = Cursor::point(block, text);
        }
    }
}
