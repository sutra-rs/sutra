use rapidhash::RapidHashMap;
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use toml::Value;

pub use zurich::chord::Chord;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Keymap<C>(RapidHashMap<Chord, Node<C>>);

impl<C> Default for Keymap<C> {
    fn default() -> Self {
        Self::new()
    }
}

pub enum Step<C> {
    Run(C),
    Wait,
    Miss,
}

impl<C> Keymap<C> {
    pub fn new() -> Self {
        Self(RapidHashMap::default())
    }

    pub fn overwrite(&mut self, top: Self) {
        overwrite(&mut self.0, top.0);
    }

    pub fn overwriting(mut self, top: Self) -> Self {
        self.overwrite(top);
        self
    }

    pub fn insert(&mut self, keys: &[Chord], cmd: C) {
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
        table.insert(last.clone(), Node::Bind(cmd));
    }

    pub fn step(&self, keys: &[Chord]) -> Step<C>
    where
        C: Clone,
    {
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
            Some(Node::Bind(cmd)) => Step::Run(cmd.clone()),
            Some(Node::Table(next)) if live(next) => Step::Wait,
            _ => Step::Miss,
        }
    }
}

fn overwrite<C>(table: &mut RapidHashMap<Chord, Node<C>>, other: RapidHashMap<Chord, Node<C>>) {
    for (chord, node) in other {
        match (table.get_mut(&chord), node) {
            (Some(Node::Table(old)), Node::Table(new)) => overwrite(old, new),
            (_, node) => {
                table.insert(chord, node);
            }
        }
    }
}

fn live<C>(table: &RapidHashMap<Chord, Node<C>>) -> bool {
    table.values().any(|node| match node {
        Node::Bind(_) => true,
        Node::Table(next) => live(next),
    })
}

impl<'de, C: Deserialize<'de>> Deserialize<'de> for Keymap<C> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Node::deserialize(d)? {
            Node::Table(table) => Ok(Keymap(table)),
            Node::Bind(_) => Err(D::Error::custom("expected a table of keys")),
        }
    }
}

#[macro_export]
macro_rules! keymap {
    { $( $( $first:ident $(+ $rest:ident)* )+ = $cmd:expr ),* $(,)? } => {{
        #[allow(unused_mut)]
        let mut keymap = $crate::keymap::Keymap::new();
        $(
            keymap.insert(
                &[$({
                    let text = concat!(stringify!($first) $(, "+", stringify!($rest))*);
                    text.parse::<$crate::keymap::Chord>()
                        .unwrap_or_else(|e| panic!("{text}: {e}"))
                }),+],
                $cmd.into(),
            );
        )*
        keymap
    }};
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Node<C> {
    Bind(C),
    Table(RapidHashMap<Chord, Node<C>>),
}

impl<'de, C: Deserialize<'de>> Deserialize<'de> for Node<C> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Node::from_value(Value::deserialize(d)?, "").map_err(D::Error::custom)
    }
}

impl<'de, C: Deserialize<'de>> Node<C> {
    fn from_value(value: Value, path: &str) -> Result<Self, String> {
        match value {
            Value::Table(t) if !t.contains_key("command") => t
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
            value => C::deserialize(value)
                .map(Node::Bind)
                .map_err(|e| format!("{path}: {}", e.to_string().trim_end())),
        }
    }
}
