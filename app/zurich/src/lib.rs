use std::sync::Arc;

use sutra_engine::{Buffer, Transaction, ropey::Rope};
use zgui::prelude::*;

use crate::{bus::Change, deco::Decorations, lexeme::Grammar};

pub mod bus;
pub mod deco;
pub mod lexeme;
pub mod ui;

pub extern crate cstree;

pub struct Model<T: Grammar> {
    pub(crate) buf: StoredValue<Buffer>,
    pub(crate) decos: Decorations<T>,
    pub(crate) edit_handler: Arc<dyn Fn(Change) + Send + Sync>,
}

impl<T: Grammar> Model<T> {
    pub fn new(buffer: Buffer) -> Self {
        Self {
            buf: StoredValue::new(buffer),
            decos: Decorations::default(),
            edit_handler: Arc::new(|_| {}),
        }
    }

    pub fn on_change(&mut self, f: impl Fn(Change) + Send + Sync + 'static) {
        self.edit_handler = Arc::new(f);
    }

    pub fn rope(&self) -> Rope {
        self.buf.with_value(|b| b.text().clone())
    }

    pub fn with<R>(&self, f: impl FnOnce(&Buffer) -> R) -> R {
        self.buf.with_value(f)
    }

    pub fn with_text<R>(&self, f: impl FnOnce(&Buffer) -> R) -> R {
        self.buf.with_value(f)
    }

    pub fn apply(&self, tx: &Transaction) {
        self.buf.update_value(|b| b.apply(tx));
    }

    pub fn set_text(&self, rope: Rope) {
        self.buf.with_value(|buf| {
            self.buf.set_value(Buffer::from_rope(rope, buf.line_type));
        });
    }

    pub fn set_decorations(&mut self, decos: Decorations<T>) {
        self.decos = decos;
    }
}
