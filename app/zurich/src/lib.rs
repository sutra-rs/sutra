use std::sync::Arc;

use sutra_engine::{Buffer, Transaction, ropey::Rope};
use zgui::{prelude::*, reactive::Store};

use crate::{bus::Change, deco::Decorations, lexeme::Grammar};

pub mod bus;
pub mod deco;
pub mod lexeme;
pub mod ui;

pub extern crate cstree;

pub struct Model<T: Grammar> {
    pub(crate) buf: RwSignal<Buffer>,
    pub(crate) decos: RwSignal<Decorations<T>, LocalStorage>,
    pub(crate) edit_handler: StoredValue<Arc<dyn Fn(Change) + Send + Sync>>,
    pub(crate) grammar: StoredValue<T, LocalStorage>,
}

impl<T: Grammar> Clone for Model<T> { fn clone(&self) -> Self { *self } }
impl<T: Grammar> Copy for Model<T> {}

impl<T: Grammar> Model<T> {
    pub fn new(buffer: Buffer) -> Self {
        Self {
            buf: RwSignal::new(buffer),
            decos: RwSignal::new_local(Decorations::default()),
            edit_handler: StoredValue::new(Arc::new(|_| {})),
            grammar: StoredValue::new_local(T::default(), ),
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

    pub fn set_text(&self, rope: Rope) {
        let line_type = self.buf.read_untracked().line_type;
        self.buf.set(Buffer::from_rope(rope, line_type));
    }

    pub fn set_decorations(&mut self, decos: Decorations<T>) {
        self.decos.set(decos);
    }
}
