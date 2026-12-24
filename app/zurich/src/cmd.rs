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
            "newline" => |_, buf| buf.break_line();
            "left" => |_, buf| buf.move_selection(-1, false);
            "expand_left" => |_, buf|  buf.move_selection(-1, true);
            "right" => |_, buf|  buf.move_selection(1, false);
            "expand_right" => |_, buf| buf.move_selection(1, true);
            "select_all" => |_, buf| buf.select_all();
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
