use std::range::Range;

use ropey::Rope;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    anchor: usize,
    head: usize,
}

impl Cursor {
    pub fn new(anchor: usize, head: usize) -> Self {
        assert!(anchor != head, "0-width cursor");
        Self { anchor, head }
    }

    pub fn block(&self, text: &Rope) -> usize {
        if self.head > self.anchor {
            text.floor_char_boundary(self.head - 1)
        } else {
            self.head
        }
    }

    #[inline]
    pub fn anchor(&self) -> usize {
        self.anchor
    }

    #[inline]
    pub fn head(&self) -> usize {
        self.head
    }

    #[inline]
    pub fn range(&self) -> Range<usize> {
        Range {
            start: self.anchor.min(self.head),
            end: self.anchor.max(self.head),
        }
    }

    pub fn shrink_head(&mut self) {
        self.head = self.anchor.saturating_add(1);
    }

    pub fn shrink_anchor(&mut self) {
        self.anchor = self.head.saturating_sub(1);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    cursors: Vec<Cursor>,
    primary_index: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            cursors: vec![Cursor::new(0,1)],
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

    pub fn advance(&mut self, delta: isize) {
        for cursor in &mut self.cursors {
            cursor.anchor = cursor.anchor.saturating_add_signed(delta);
            cursor.head = cursor.head.saturating_add_signed(delta);
        }
    }

    pub fn right(&mut self) {
        for cursor in &mut self.cursors {
            cursor.anchor = cursor.head;
            cursor.head += 1;
        }
    }

    pub fn right_saturating(&mut self, length: usize) {
        for cursor in &mut self.cursors {
            if cursor.head == length + 1 {
                continue;
            }
            cursor.anchor = cursor.head;
            cursor.head += 1;
        }
    }

    pub fn advance_saturating(&mut self, delta: isize, length: usize) {
        for cursor in &mut self.cursors {
            cursor.anchor = cursor.anchor.saturating_add_signed(delta).min(length);
            cursor.head = cursor.head.saturating_add_signed(delta).min(length);
        }
    }

    pub fn advance_head(&mut self, delta: isize) {
        for cursor in &mut self.cursors {
            cursor.head = cursor.head.saturating_add_signed(delta);
        }
    }

    pub fn advance_head_saturating(&mut self, delta: isize, length: usize) {
        for cursor in &mut self.cursors {
            cursor.head = cursor.head.saturating_add_signed(delta).min(length);
        }
    }

    pub fn set(&mut self, cursor: Cursor) {
        self.cursors.clear();
        self.add(cursor);
    }

    pub fn collapse(&mut self) {
        self.cursors.drain(0..self.cursors.len() - 1);
        self.primary_index = 0;
    }

    pub fn normalize(&mut self) {
        for cursor in &mut self.cursors {
            if cursor.head == cursor.anchor {
                cursor.head += 1;
            }
        }
    }

    pub fn shrink_heads(&mut self) {
        for cursor in &mut self.cursors {
            cursor.shrink_head();
        }
    }

    pub fn shrink_anchors(&mut self) {
        for cursor in &mut self.cursors {
            cursor.shrink_anchor();
        }
    }

    pub fn cursors(&self) -> &[Cursor] {
        &self.cursors
    }

    pub fn lines(&self) -> Vec<usize> {
        self.cursors()
            .iter()
            .flat_map(|c| [c.anchor, c.head])
            .collect::<Vec<usize>>()
    }
}
