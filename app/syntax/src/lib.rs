use std::sync::Arc;

use cstree::{
    Syntax,
    build::{GreenNodeBuilder, NodeCache},
    interning::{MultiThreadedTokenInterner, new_threaded_interner},
    syntax::{ResolvedNode, SyntaxNode},
};

use ropey::{Rope, RopeSlice};
use sutra_zurich::lexeme::Grammar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Selection,
}

impl sutra_zurich::lexeme::Style for Style {
    fn class(&self) -> &str {
        match self {
            Style::Selection => "selection",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Syntax)]
#[repr(u32)]
pub enum SyntaxKind {
    Root,
    Newline,
    Text,
    Whitespace,
}

impl sutra_zurich::Syntax for SyntaxKind {
    fn newline() -> Self {
        SyntaxKind::Newline
    }
}

#[derive(Debug)]
pub struct BufferGrammar {
    cache: NodeCache<'static, Interner>,
}

impl Default for BufferGrammar {
    fn default() -> Self {
        let interner = Arc::new(new_threaded_interner());
        let cache = NodeCache::from_interner(interner);
        BufferGrammar { cache }
    }
}

impl Grammar for BufferGrammar {
    type Style = Style;
    type Syntax = SyntaxKind;

    fn parse(&mut self, src: &Rope) -> ResolvedNode<Self::Syntax> {
        let mut p = Parser {
            tokens: lex(src),
            pos: 0,
            builder: GreenNodeBuilder::with_cache(&mut self.cache),
        };
        p.parse_root();
        let (green, _) = p.builder.finish();
        SyntaxNode::new_root_with_resolver(green, self.cache.interner().clone())
    }
}

type Interner = Arc<MultiThreadedTokenInterner>;

struct Parser<'s, 'c> {
    tokens: Vec<(SyntaxKind, RopeSlice<'s>)>,
    pos: usize,
    builder: GreenNodeBuilder<'c, 'static, SyntaxKind, Interner>,
}

impl Parser<'_, '_> {
    fn peek(&self) -> Option<SyntaxKind> {
        self.tokens.get(self.pos).map(|t| t.0)
    }

    fn bump(&mut self) {
        let (kind, text) = self.tokens[self.pos];
        self.builder.token(kind, text.as_str().unwrap());
        self.pos += 1;
    }

    fn parse_root(&mut self) {
        self.builder.start_node(SyntaxKind::Root);
        while let Some(_kind) = self.peek() {
            self.bump();
        }
        self.builder.finish_node();
    }
}

pub fn lex(src: &Rope) -> Vec<(SyntaxKind, RopeSlice<'_>)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut pos = 0;
    let mut cur: Option<SyntaxKind> = None;

    for c in src.chars() {
        let kind = classify(c);
        if let Some(prev) = cur
            && (prev == SyntaxKind::Newline || prev != kind)
        {
            out.push((prev, src.slice(start..pos)));
            start = pos;
        }
        cur = Some(kind);
        pos += c.len_utf8();
    }
    if let Some(prev) = cur {
        out.push((prev, src.slice(start..pos)));
    }
    out
}

fn classify(c: char) -> SyntaxKind {
    match c {
        '\n' => SyntaxKind::Newline,
        c if c.is_whitespace() => SyntaxKind::Whitespace,
        _ => SyntaxKind::Text,
    }
}
