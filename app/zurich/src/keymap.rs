use std::{
    fmt::{Display, Formatter, Write},
    str::FromStr,
};

use crate::keymap;
use rapidhash::RapidHashMap;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use thiserror::Error;
use toml::Value;
use zgui::vocab::{Key, Modifiers, NamedKey};

#[derive(Debug, Clone, PartialEq, Eq, Hash, SerializeDisplay, DeserializeFromStr)]
pub struct Chord {
    pub code: Key,
    pub modifiers: Modifiers,
}

const MODIFIERS: [(&str, Modifiers); 4] = [
    ("ctrl", Modifiers::CONTROL),
    ("alt", Modifiers::ALT),
    ("shift", Modifiers::SHIFT),
    ("meta", Modifiers::META),
];

impl Display for Chord {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (name, modifier) in MODIFIERS {
            if self.modifiers.contains(modifier) {
                write!(f, "{name}+")?;
            }
        }
        match &self.code {
            Key::Named(NamedKey::Space) => f.write_str("Space"),
            Key::Dead(_) => f.write_str("Dead"),
            key => f.write_str(key.as_str().unwrap_or("Unidentified")),
        }
    }
}

impl FromStr for Chord {
    type Err = ChordError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts: Vec<&str> = s.split('+').map(str::trim).collect();
        let key = if parts.ends_with(&["", ""]) {
            parts.truncate(parts.len() - 2);
            "+"
        } else {
            parts.pop().unwrap_or_default()
        };
        let mut modifiers = Modifiers::NONE;
        for part in parts {
            let Some(&(_, modifier)) = MODIFIERS
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(part))
            else {
                return Err(ChordError::UnknownModifier(part.to_owned()));
            };
            if modifiers.contains(modifier) {
                return Err(ChordError::RepeatedModifier(part.to_owned()));
            }
            modifiers |= modifier;
        }
        Ok(Chord {
            code: parse_key(key)?,
            modifiers,
        })
    }
}

fn parse_key(text: &str) -> Result<Key, ChordError> {
    if text.is_empty() {
        return Err(ChordError::MissingKey);
    }
    if text.eq_ignore_ascii_case("space") {
        return Ok(Key::Named(NamedKey::Space));
    }
    let mut chars = text.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return Ok(Key::character(c.to_lowercase().collect::<String>()));
    }
    NamedKey::ALL
        .iter()
        .find(|named| named.as_str().eq_ignore_ascii_case(text))
        .map(|&named| Key::Named(named))
        .ok_or_else(|| ChordError::UnknownKey(text.to_owned()))
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChordError {
    #[error("`{0}` is not a modifier")]
    UnknownModifier(String),
    #[error("`{0}` is given more than once")]
    RepeatedModifier(String),
    #[error("`{0}` is not a key")]
    UnknownKey(String),
    #[error("the chord has no key")]
    MissingKey,
}

#[derive(Debug, Serialize)]
pub struct Keymap(RapidHashMap<Chord, Node>);

pub enum Step<'a> {
    Run(&'a str),
    Wait,
    Miss,
}

impl Keymap {
    pub fn new() -> Self {
        Self(RapidHashMap::default())
    }

    pub fn insert(&mut self, keys: &[Chord], bind: Bind) {
        let Some((last, init)) = keys.split_last() else {
            return;
        };
        let mut table = &mut self.0;
        for key in init {
            let node = table
                .entry(key.clone())
                .or_insert_with(|| Node::Table(RapidHashMap::default()));
            if !matches!(node, Node::Table(_)) {
                *node = Node::Table(RapidHashMap::default());
            }
            let Node::Table(next) = node else {
                unreachable!()
            };
            table = next;
        }
        table.insert(last.clone(), Node::Bind(bind));
    }

    pub fn step(&self, keys: &[Chord], cx: &impl Context) -> Step<'_> {
        let Some((last, init)) = keys.split_last() else {
            return Step::Miss;
        };
        let mut table = &self.0;
        for key in init {
            match table.get(key) {
                Some(Node::Table(next)) => table = next,
                _ => return Step::Miss,
            }
        }
        match table.get(last) {
            Some(Node::Bind(bind)) if bind.when.eval(cx) => Step::Run(&bind.command),
            Some(Node::Table(next)) if live(next, cx) => Step::Wait,
            _ => Step::Miss,
        }
    }
}

fn live(table: &RapidHashMap<Chord, Node>, cx: &impl Context) -> bool {
    table.values().any(|node| match node {
        Node::Bind(bind) => bind.when.eval(cx),
        Node::Table(next) => live(next, cx),
    })
}

impl<'de> Deserialize<'de> for Keymap {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Node::deserialize(d)? {
            Node::Table(table) => Ok(Keymap(table)),
            Node::Bind(_) => Err(D::Error::custom("expected a table of keys")),
        }
    }
}

impl Default for Keymap {
    fn default() -> Self {
        keymap! {
            Enter => "newline";
            ArrowLeft => "left";
            Shift+ArrowLeft => "expand_left";
            Shift+ArrowRight => "expand_right";
            ArrowRight => "right";
            Ctrl+A => "select_all";
        }
    }
}

#[macro_export]
macro_rules! keymap {
    { $( $( $first:ident $(+ $rest:ident)* )+ => $cmd:expr );* $(;)? } => {{
        let mut keymap = $crate::keymap::Keymap::new();
        $(
            keymap.insert(
                &[$({
                    let text = concat!(stringify!($first) $(, "+", stringify!($rest))*);
                    text.parse::<$crate::keymap::Chord>()
                        .unwrap_or_else(|e| panic!("{text}: {e}"))
                }),+],
                $crate::keymap::Bind::always($cmd.into()),
            );
        )*
        keymap
    }};
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Node {
    Bind(Bind),
    Table(RapidHashMap<Chord, Node>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Bind {
    command: String,
    when: Pred,
}

impl Bind {
    pub fn always(command: String) -> Self {
        Bind {
            command,
            when: Pred::True,
        }
    }
}

#[derive(Debug, Clone, PartialEq, SerializeDisplay, DeserializeFromStr)]
pub enum Pred {
    True,
    Eq(String, toml::Value),
    Not(Box<Pred>),
    And(Vec<Pred>),
    Or(Vec<Pred>),
}

pub trait Context: Clone + Send + Sync {
    fn get(&self, name: &str) -> Option<Value>;
}

impl Pred {
    pub fn eval(&self, cx: &impl Context) -> bool {
        match self {
            Pred::True => true,
            Pred::Eq(name, value) => cx.get(name).as_ref() == Some(value),
            Pred::Not(pred) => !pred.eval(cx),
            Pred::And(preds) => preds.iter().all(|p| p.eval(cx)),
            Pred::Or(preds) => preds.iter().any(|p| p.eval(cx)),
        }
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Node::from_value(toml::Value::deserialize(d)?, "").map_err(D::Error::custom)
    }
}

impl Node {
    fn from_value(value: toml::Value, path: &str) -> Result<Self, String> {
        use toml::Value;
        match value {
            Value::String(command) => Ok(Node::Bind(Bind {
                command,
                when: Pred::True,
            })),
            Value::Table(mut t) if t.contains_key("command") => {
                let Some(Value::String(command)) = t.remove("command") else {
                    return Err(format!("{path}.command: expected a string"));
                };
                let when = match t.remove("when") {
                    None => Pred::True,
                    Some(Value::String(s)) => s.parse().map_err(|e| format!("{path}.when: {e}"))?,
                    Some(_) => return Err(format!("{path}.when: expected a string")),
                };
                if let Some(k) = t.keys().next() {
                    return Err(format!("{path}: unknown field `{k}`"));
                }
                Ok(Node::Bind(Bind { command, when }))
            }
            Value::Table(t) => t
                .into_iter()
                .map(|(k, v)| {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path} {k}")
                    };
                    let chord = k.parse::<Chord>().map_err(|e| format!("{p}: {e}"))?;
                    Node::from_value(v, &p).map(|n| (chord, n))
                })
                .collect::<Result<_, _>>()
                .map(Node::Table),
            other => Err(format!(
                "{path}: expected a string or a table but found {}",
                other.type_str()
            )),
        }
    }
}

impl Display for Pred {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Pred::True => write!(f, "true"),
            Pred::Eq(sym, value) => write!(f, "{sym} == {value}"),
            Pred::Not(pred) => write!(f, "!({pred})"),
            Pred::And(preds) => write_joined(f, preds, " && "),
            Pred::Or(preds) => write_joined(f, preds, " || "),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum PredError {
    #[error("expected {expected} at byte {at}, found {found}")]
    Expected {
        expected: &'static str,
        found: Found,
        at: usize,
    },
    #[error("the string at byte {at} is not closed")]
    UnclosedString { at: usize },
    #[error("invalid escape at byte {at}")]
    InvalidEscape { at: usize },
    #[error("`{text}` at byte {at} is not a number")]
    InvalidNumber { text: String, at: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Char(char),
    End,
}

impl Display for Found {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Found::Char(c) => write!(f, "`{c}`"),
            Found::End => write!(f, "the end"),
        }
    }
}

impl FromStr for Pred {
    type Err = PredError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut p = Parser { src: s, pos: 0 };
        let pred = p.or()?;
        p.skip_ws();
        if p.peek().is_some() {
            return Err(p.expected("`&&`, `||` or the end"));
        }
        Ok(pred)
    }
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        let src: &'a str = self.src;
        &src[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn skip_ws(&mut self) {
        let rest = self.rest();
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip_ws();
        if self.rest().starts_with(token) {
            self.pos += token.len();
            true
        } else {
            false
        }
    }

    fn expected(&self, expected: &'static str) -> PredError {
        PredError::Expected {
            expected,
            found: self.peek().map_or(Found::End, Found::Char),
            at: self.pos,
        }
    }

    fn or(&mut self) -> Result<Pred, PredError> {
        let mut items = vec![self.and()?];
        while self.eat("||") {
            items.push(self.and()?);
        }
        Ok(collapse(items, Pred::Or))
    }

    fn and(&mut self) -> Result<Pred, PredError> {
        let mut items = vec![self.not()?];
        while self.eat("&&") {
            items.push(self.not()?);
        }
        Ok(collapse(items, Pred::And))
    }

    fn not(&mut self) -> Result<Pred, PredError> {
        if self.eat("!") {
            Ok(Pred::Not(Box::new(self.not()?)))
        } else {
            self.atom()
        }
    }

    fn atom(&mut self) -> Result<Pred, PredError> {
        if self.eat("(") {
            let pred = self.or()?;
            if !self.eat(")") {
                return Err(self.expected("`)`"));
            }
            return Ok(pred);
        }
        let Some(name) = self.ident() else {
            return Err(self.expected("a condition"));
        };
        match name {
            "true" => return Ok(Pred::True),
            "false" => return Ok(Pred::Not(Box::new(Pred::True))),
            _ => {}
        }
        let name = name.to_owned();
        if self.eat("==") {
            Ok(Pred::Eq(name, self.value()?))
        } else if self.eat("!=") {
            Ok(Pred::Not(Box::new(Pred::Eq(name, self.value()?))))
        } else {
            Ok(Pred::Eq(name, Value::Boolean(true)))
        }
    }

    fn ident(&mut self) -> Option<&'a str> {
        self.skip_ws();
        let rest = self.rest();
        let mut chars = rest.char_indices();
        match chars.next() {
            Some((_, c)) if c.is_alphabetic() || c == '_' => {}
            _ => return None,
        }
        let end = chars
            .find(|&(_, c)| !(c.is_alphanumeric() || matches!(c, '_' | '.' | '-')))
            .map_or(rest.len(), |(i, _)| i);
        self.pos += end;
        Some(&rest[..end])
    }

    fn value(&mut self) -> Result<Value, PredError> {
        self.skip_ws();
        match self.peek() {
            Some('"') => self.basic_string().map(Value::String),
            Some('\'') => self.literal_string().map(Value::String),
            Some(c) if c.is_ascii_digit() || c == '-' || c == '+' => self.number(),
            _ => match self.ident() {
                Some("true") => Ok(Value::Boolean(true)),
                Some("false") => Ok(Value::Boolean(false)),
                Some(word) => Ok(Value::String(word.to_owned())),
                None => Err(self.expected("a value")),
            },
        }
    }

    fn number(&mut self) -> Result<Value, PredError> {
        let at = self.pos;
        let rest = self.rest();
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '+' | '-')))
            .unwrap_or(rest.len());
        let text = &rest[..end];
        self.pos += end;
        let digits = text.replace('_', "");
        if let Ok(i) = digits.parse::<i64>() {
            return Ok(Value::Integer(i));
        }
        match digits.parse::<f64>() {
            Ok(f) if f.is_finite() => Ok(Value::Float(f)),
            _ => Err(PredError::InvalidNumber {
                text: text.to_owned(),
                at,
            }),
        }
    }

    fn basic_string(&mut self) -> Result<String, PredError> {
        let start = self.pos;
        let mut out = String::new();
        let mut chars = self.rest().char_indices().skip(1);
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.pos += i + 1;
                    return Ok(out);
                }
                '\\' => {
                    let at = start + i;
                    let Some((_, e)) = chars.next() else { break };
                    let ch = match e {
                        '"' => '"',
                        '\\' => '\\',
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        'b' => '\u{8}',
                        'f' => '\u{c}',
                        'u' | 'U' => {
                            let len = if e == 'u' { 4 } else { 8 };
                            let hex: String = chars.by_ref().take(len).map(|(_, c)| c).collect();
                            (hex.len() == len && hex.chars().all(|c| c.is_ascii_hexdigit()))
                                .then(|| u32::from_str_radix(&hex, 16).ok())
                                .flatten()
                                .and_then(char::from_u32)
                                .ok_or(PredError::InvalidEscape { at })?
                        }
                        _ => return Err(PredError::InvalidEscape { at }),
                    };
                    out.push(ch);
                }
                c => out.push(c),
            }
        }
        Err(PredError::UnclosedString { at: start })
    }

    fn literal_string(&mut self) -> Result<String, PredError> {
        let start = self.pos;
        let body = &self.rest()[1..];
        let end = body
            .find('\'')
            .ok_or(PredError::UnclosedString { at: start })?;
        self.pos += end + 2;
        Ok(body[..end].to_owned())
    }
}

fn collapse(mut items: Vec<Pred>, wrap: fn(Vec<Pred>) -> Pred) -> Pred {
    if items.len() == 1 {
        items.remove(0)
    } else {
        wrap(items)
    }
}

fn write_joined<W: Write, I, T>(out: &mut W, iter: I, sep: &str) -> std::fmt::Result
where
    I: IntoIterator<Item = T>,
    T: std::fmt::Display,
{
    let mut iter = iter.into_iter();
    if let Some(first) = iter.next() {
        write!(out, "{first}")?;
        for item in iter {
            write!(out, "{sep}{item}")?;
        }
    }
    Ok(())
}
