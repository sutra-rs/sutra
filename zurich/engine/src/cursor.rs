use std::range::Range;

use ropey::Rope;

use crate::text::{next, prev};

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

    pub fn point(block: usize, text: &Rope) -> Self {
        Self::new(block, head_after(text, block))
    }

    pub fn block(&self, text: &Rope) -> usize {
        if self.head > self.anchor {
            if self.head > text.len() {
                text.len()
            } else {
                prev(text, self.head)
            }
        } else {
            self.head
        }
    }

    pub fn extend_to(&self, block: usize, text: &Rope) -> Self {
        let head = if block >= self.anchor {
            head_after(text, block)
        } else {
            block
        };
        Self::new(self.anchor, head)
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

    pub fn span(&self, text: &Rope) -> Range<usize> {
        let block = self.block(text);
        Range {
            start: self.anchor.min(block),
            end: self.anchor.max(block),
        }
    }
}

fn head_after(text: &Rope, block: usize) -> usize {
    if block >= text.len() {
        text.len() + 1
    } else {
        next(text, block)
    }
}
