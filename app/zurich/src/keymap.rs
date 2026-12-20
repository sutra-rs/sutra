use std::{
    collections::HashMap,
    fmt::{Display, Formatter, Write},
    str::FromStr,
};

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use thiserror::Error;
use toml::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct Keymap(HashMap<String, Bind>);

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Node {
    Bind(Bind),
    Table(HashMap<String, Node>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Bind {
    command: String,
    when: Pred,
}

#[derive(Debug, Clone, PartialEq, SerializeDisplay, DeserializeFromStr)]
pub enum Pred {
    True,
    Eq(String, toml::Value),
    Not(Box<Pred>),
    And(Vec<Pred>),
    Or(Vec<Pred>),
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
                        format!("{path}.{k}")
                    };
                    Node::from_value(v, &p).map(|n| (k, n))
                })
                .collect::<Result<_, _>>()
                .map(Node::Table),
            other => Err(format!(
                "{path}: expected a string or a table, found {}",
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
