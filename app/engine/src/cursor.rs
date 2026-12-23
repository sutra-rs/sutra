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
}
