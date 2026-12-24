use sutra_engine::{Buffer, Transaction, ropey::Rope};
use zgui::prelude::*;

use crate::{
    bus::{Event, Flow, InputHandler},
    lexeme::Grammar,
};

pub use crate::lexeme::{Style, Syntax};

pub mod bus;
pub mod chords;
pub mod deco;
pub mod lexeme;
pub mod ui;

pub extern crate cstree;
pub extern crate toml;

pub struct Model<T: Grammar> {
    pub(crate) buf: RwSignal<Buffer>,
    pub(crate) handler: StoredValue<Box<dyn InputHandler>, LocalStorage>,
    pub(crate) grammar: StoredValue<T, LocalStorage>,
}

impl<T: Grammar> Clone for Model<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Grammar> Copy for Model<T> {}

impl<T: Grammar> Model<T> {
    pub fn new(buf: RwSignal<Buffer>, handler: Box<dyn InputHandler>) -> Self {
        Self {
            buf,
            handler: StoredValue::new_local(handler),
            grammar: StoredValue::new_local(T::default()),
        }
    }

    pub fn dispatch(&self, event: Event<'_>) {
        self.buf.update(|buf| {
            self.handler.update_value(|handler| {
                let _ = handler.handle(event, buf);
            });
        });
    }

    pub fn handle(&self, event: Event<'_>) -> Flow {
        self.buf
            .try_update(|buf| {
                self.handler
                    .try_update_value(|handler| handler.handle(event, buf))
            })
            .flatten()
            .unwrap_or(Flow::Pass)
    }

    pub fn rope(&self) -> Rope {
        self.buf.with(|b| b.text().clone())
    }

    pub fn apply(&self, tx: &Transaction) {
        self.buf.update(|buf| buf.apply(tx));
    }
}
