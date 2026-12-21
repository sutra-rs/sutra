use crate::{commands, keymap::Context};
use rapidhash::RapidHashMap;
use sutra_engine::Buffer;

pub struct Commands<T: Context>(RapidHashMap<String, CommandHandler<T>>);

pub type CommandHandler<T> = fn(T, &mut Buffer) -> ();

impl<T: Context> Commands<T> {
    pub fn extend(&mut self, other: Commands<T>) {
        self.0.extend(other.0);
    }

    pub fn get(&self, name: &str) -> Option<CommandHandler<T>> {
        self.0.get(name).copied()
    }
}

impl<T: Context> Default for Commands<T> {
    fn default() -> Self {
        commands! {
            "newline" => |_, buf| {
                buf.break_line();
            };
            "left" => |_, buf| {
                buf.left();
            };
            "expand_left" => |_, buf| {
                buf.expand_left();
            };
            "right" => |_, buf| {
                buf.right();
            };
            "expand_right" => |_, buf| {
                buf.expand_right();
            };
            "select_all" => |_, buf| {
                buf.select_all();
            };
            "multicursor" => |_, buf| {
                buf.multicursor();
            }
        }
    }
}

#[macro_export]
macro_rules! commands {
    {$($name:expr => $body:expr);* $(;)?} => {
        {
            let mut cmds: rapidhash::RapidHashMap<String, $crate::cmd::CommandHandler<T>> = Default::default();
            $(
                cmds.insert(format!("{}", $name), $body);
            )*
            $crate::cmd::Commands(cmds)
        }
    };
}
