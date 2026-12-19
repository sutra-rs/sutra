use text_size::TextRange;

use crate::lexeme::Syntax;
use crate::lexeme::{Grammar, Lexeme, Line, Mark};

#[derive(Debug, PartialEq)]
pub struct Decoration<T: Grammar> {
    pub range: TextRange,
    pub mark: Mark<T::Style>,
}

#[derive(Debug, PartialEq)]
pub struct Decorations<T: Grammar> {
    items: Vec<Decoration<T>>,
}

impl<T: Grammar> Default for Decorations<T> {
    fn default() -> Self {
        Self {
            items: Vec::default(),
        }
    }
}

impl<T: Grammar> Decorations<T> {
    pub fn add(&mut self, range: TextRange, mark: Mark<T::Style>) {
        self.items.push(Decoration { range, mark });
    }

    pub fn items(&self) -> &[Decoration<T>] {
        &self.items
    }

    // todo: improve
    pub fn extend_clone(&mut self, other: &Decorations<T>) {
        for item in &other.items {
            self.items.push(item.clone());
        }
    }

    pub fn clear(&mut self, mark: Mark<T::Style>) {
        self.items.retain(|d| d.mark != mark);
    }

    pub fn apply_edit(&mut self, at: u32, removed: u32, inserted: u32) {
        let end = at + removed;
        let map = |p: u32| {
            if p <= at {
                p
            } else if p >= end {
                p - removed + inserted
            } else {
                at
            }
        };
        for d in &mut self.items {
            let (s, e) = (map(d.range.start().into()), map(d.range.end().into()));
            d.range = TextRange::new(s.into(), e.into());
        }
        self.items.retain(|d| !d.range.is_empty());
    }
}

pub fn decorate<T: Grammar>(lines: &[Line<T>], decos: &Decorations<T>) -> Vec<Line<T>> {
    lines
        .iter()
        .map(|line| {
            let mut pieces: Vec<Lexeme<T>> = line
                .pieces
                .iter()
                .flat_map(|p| split_piece(p, decos))
                .collect();
            for d in decos.items.iter().filter(|d| d.range.is_empty()) {
                let at = u32::from(d.range.start());
                if at < line.start || at > line.end {
                    continue;
                }
                let i = pieces.partition_point(|p| p.start < at);
                let kind = pieces
                    .get(i)
                    .or(pieces.last())
                    .map_or(T::Syntax::newline(), |p| p.kind);
                pieces.insert(
                    i,
                    Lexeme {
                        kind,
                        text: String::new(),
                        start: at,
                        marks: vec![d.mark],
                    },
                );
            }
            Line {
                start: line.start,
                end: line.end,
                pieces,
            }
        })
        .collect()
}

fn split_piece<T: Grammar>(p: &Lexeme<T>, decos: &Decorations<T>) -> Vec<Lexeme<T>> {
    let end = p.start + p.text.len() as u32;
    let mut cuts = vec![p.start, end];
    for d in &decos.items {
        for b in [u32::from(d.range.start()), u32::from(d.range.end())] {
            if b > p.start && b < end && p.text.is_char_boundary((b - p.start) as usize) {
                cuts.push(b);
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();

    cuts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            Lexeme {
                kind: p.kind,
                text: p.text[(a - p.start) as usize..(b - p.start) as usize].to_string(),
                start: a,
                marks: decos
                    .items
                    .iter()
                    .filter(|d| u32::from(d.range.start()) <= a && b <= u32::from(d.range.end()))
                    .map(|d| d.mark)
                    .collect(),
            }
        })
        .collect()
}

impl<T: Grammar> Clone for Decorations<T> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
        }
    }
}

impl<T: Grammar> Clone for Decoration<T> {
    fn clone(&self) -> Self {
        Self {
            range: self.range,
            mark: self.mark,
        }
    }
}
