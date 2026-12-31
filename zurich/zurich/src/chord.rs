use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

use serde_with::{DeserializeFromStr, SerializeDisplay};
use thiserror::Error;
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
            if part.eq_ignore_ascii_case("mod") {
                modifiers |= Modifiers::PRIMARY;
                continue;
            }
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
