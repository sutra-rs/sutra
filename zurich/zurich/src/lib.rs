use zurich_engine::{Buffer, Transaction, ropey::Rope};
use zgui::prelude::*;

use crate::bus::{Event, Flow, InputHandler};

pub mod bus;
pub mod chord;
pub mod deco;
pub mod ext;
pub mod input;
mod ui;

pub use crate::ui::ZurichProps;

#[derive(Clone, Copy)]
pub struct Model {
    pub(crate) buf: RwSignal<Buffer>,
    pub(crate) input_ref: Option<NodeRef>,
    pub(crate) handler: StoredValue<Box<dyn InputHandler>, LocalStorage>,
}

impl Model {
    pub fn new(buf: RwSignal<Buffer>, handler: Box<dyn InputHandler>) -> Self {
        Self {
            buf,
            input_ref: None,
            handler: StoredValue::new_local(handler),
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

    pub fn focus(&self) {
        // todo: remove expect
        let input_ref = self.input_ref.expect("zurich is not mounted");
        input_ref.focus();
    }
}
