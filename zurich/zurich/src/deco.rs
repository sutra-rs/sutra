use std::range::Range;

use zurich_engine::Buffer;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Line {
    pub start: usize,
    pub end: usize,
    pub pieces: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Piece {
    pub text: String,
    pub class: String,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Style {
    Selection,
    Block,
    Bar,
    Other(&'static str),
}

impl Style {
    pub fn class(&self) -> &'static str {
        match self {
            Style::Selection => "selection",
            Style::Bar => "bar",
            Style::Block => "block",
            Style::Other(c) => c,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Decoration {
    pub range: Range<usize>,
    pub style: Style,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Decorations {
    items: Vec<Decoration>,
}

impl Decorations {
    pub fn add(&mut self, range: Range<usize>, style: Style) {
        self.items.push(Decoration { range, style });
    }

    pub fn items(&self) -> &[Decoration] {
        &self.items
    }

    pub fn plus(self, other: Decorations) -> Self {
        let items = self.items.into_iter().chain(other.items).collect();
        Self { items }
    }

    // todo: improve
    pub fn extend_clone(&mut self, other: &Decorations) {
        for item in &other.items {
            self.items.push(item.clone());
        }
    }

    pub fn clear(&mut self, style: &Style) {
        self.items.retain(|d| d.style != *style);
    }
}

pub(crate) fn layout(buf: &Buffer, decos: &Decorations) -> Vec<Line> {
    let mut sorted = decos.items.clone();
    sorted.sort_by_key(|d| d.range.start);
    let mut waiting = sorted.into_iter().peekable();
    let mut active: Vec<Decoration> = Vec::new();
    let mut start = 0;
    buf.lines()
        .map(|raw| {
            let text = buf.trim_line(raw).to_string();
            let end = start + text.len();
            active.retain(|d| d.range.end > start);
            while let Some(d) = waiting.next_if(|d| d.range.start <= end) {
                active.push(d);
            }
            let line = Line {
                start,
                end,
                pieces: split(start, &text, &active),
            };
            start += raw.len();
            line
        })
        .collect()
}

fn split(start: usize, text: &str, decos: &[Decoration]) -> Vec<Piece> {
    let end = start + text.len();
    let mut cuts = vec![start, end];
    for d in decos {
        for at in [d.range.start, d.range.end] {
            if at > start && at < end && text.is_char_boundary(at - start) {
                cuts.push(at);
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();

    let mut pieces = Vec::new();
    for (i, &from) in cuts.iter().enumerate() {
        for d in decos {
            if d.range.is_empty() && d.range.start == from {
                pieces.push(Piece {
                    text: String::new(),
                    class: d.style.class().to_string(),
                });
            }
        }
        if let Some(&to) = cuts.get(i + 1) {
            pieces.push(Piece {
                text: text[from - start..to - start].to_string(),
                class: classes(decos, |r| r.start <= from && to <= r.end),
            });
        }
    }

    let class = classes(decos, |r| r.start.max(start) == end && r.end > end);
    if !class.is_empty() {
        pieces.push(Piece {
            text: " ".to_string(),
            class,
        });
    }
    pieces
}

fn classes(decos: &[Decoration], covers: impl Fn(Range<usize>) -> bool) -> String {
    let names: Vec<_> = decos
        .iter()
        .filter(|d| !d.range.is_empty() && covers(d.range))
        .map(|d| d.style.class())
        .collect();
    names.join(" ")
}
