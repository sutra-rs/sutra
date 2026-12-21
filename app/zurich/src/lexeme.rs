use std::fmt::Debug;

use cstree::syntax::ResolvedNode;
use sutra_engine::ropey::Rope;

pub trait Style: Debug + Copy + Clone + PartialEq + Debug {
    fn class(&self) -> &str;
}

pub trait Syntax: cstree::Syntax + Debug {
    fn newline() -> Self;
}

pub trait Grammar: Default + 'static {
    type Style: Copy + Clone + Style;
    type Syntax: Copy + Clone + Syntax;

    fn parse(&mut self, src: &Rope) -> ResolvedNode<Self::Syntax>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lexeme<T: Grammar> {
    pub kind: T::Syntax,
    pub text: String,
    pub start: u32,
    pub marks: Vec<Mark<T::Style>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark<T: Style> {
    Deco(T),
    Bar,
    Selection,
}

impl<T: Style> Mark<T> {
    pub fn class(&self) -> &str {
        match self {
            Mark::Deco(deco) => deco.class(),
            Mark::Bar => "bar",
            Mark::Selection => "selection",
        }
    }
}

impl<T: Grammar> Lexeme<T> {
    pub fn class(&self) -> String {
        let mut iter = self.marks.iter().map(Mark::class);
        match iter.next() {
            None => String::new(),
            Some(first) => iter.fold(first.to_owned(), |mut acc, item| {
                acc.push(' ');
                acc.push_str(item);
                acc
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line<T: Grammar> {
    pub start: u32,
    pub end: u32,
    pub pieces: Vec<Lexeme<T>>,
}

pub fn to_lines<T: Grammar>(root: &ResolvedNode<T::Syntax>) -> Vec<Line<T>> {
    let mut lines = vec![Line {
        start: 0,
        end: 0,
        pieces: Vec::new(),
    }];
    for el in root.descendants_with_tokens() {
        let Some(tok) = el.as_token() else { continue };
        let start: u32 = tok.text_range().start().into();
        let end = start + tok.text().len() as u32;
        if tok.kind() == T::Syntax::newline() {
            lines.last_mut().unwrap().end = start;
            lines.push(Line {
                start: end,
                end,
                pieces: Vec::new(),
            });
            continue;
        }
        let line = lines.last_mut().unwrap();
        line.end = end;
        line.pieces.push(Lexeme {
            kind: tok.kind(),
            text: tok.text().to_string(),
            start,
            marks: Vec::new(),
        });
    }
    lines
}
