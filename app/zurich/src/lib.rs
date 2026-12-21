use std::sync::Arc;

use sutra_engine::{Buffer, Transaction, ropey::Rope};
use zgui::prelude::*;

use crate::{bus::Change, lexeme::Grammar};

pub use crate::lexeme::{Style, Syntax};

pub mod bus;
pub mod cmd;
pub mod deco;
pub mod keymap;
pub mod lexeme;
pub mod ui;

pub extern crate cstree;
pub extern crate toml;

pub struct Model<T: Grammar> {
    pub(crate) buf: RwSignal<Buffer>,
    pub(crate) edit_handler: StoredValue<Arc<dyn Fn(Change) + Send + Sync>>,
    pub(crate) grammar: StoredValue<T, LocalStorage>,
}

impl<T: Grammar> Clone for Model<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Grammar> Copy for Model<T> {}

impl<T: Grammar> Model<T> {
    pub fn new(buf: RwSignal<Buffer>) -> Self {
        Self {
            buf,
            edit_handler: StoredValue::new(Arc::new(|_| {})),
            grammar: StoredValue::new_local(T::default()),
        }
    }

    pub fn on_change(&mut self, f: impl Fn(Change) + Send + Sync + 'static) {
        self.edit_handler.set_value(Arc::new(f));
    }

    pub fn rope(&self) -> Rope {
        self.buf.with(|b| b.text().clone())
    }

    pub fn apply(&self, tx: &Transaction) {
        self.buf.update(|buf| buf.apply(tx));
    }
}
