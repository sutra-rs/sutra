use crate::{
    bus::InputHandler,
    deco::{Decorations, Style},
};
use zgui::prelude::*;
use zurich_engine::{Buffer, Cursor};

pub struct Extension {
    pub handler: Box<dyn InputHandler>,
    pub decos: Signal<Decorations, LocalStorage>,
    pub view: Option<AnyView>,
}

impl Extension {
    pub fn new(
        handler: Box<dyn InputHandler>,
        decos: Signal<Decorations, LocalStorage>,
        view: Option<AnyView>,
    ) -> Self {
        Self {
            handler,
            decos,
            view,
        }
    }

    pub fn from_handler(handler: Box<dyn InputHandler>) -> Self {
        Self {
            handler,
            decos: Signal::default(),
            view: None,
        }
    }

    pub fn with<T: Into<Extension>>(self, next: T) -> Extension {
        let next = next.into();
        let handler = self.handler.or(next.handler);
        let (first, second) = (self.decos, next.decos);
        let decos = Signal::derive_local(move || first.get().plus(second.get()));
        let view = match (self.view, next.view) {
            (Some(first), Some(second)) => Some(AnyView::new((first, second))),
            (first, second) => first.or(second),
        };
        Self::new(handler.mk(), decos, view)
    }
}

impl<H: InputHandler> From<(H, Decorations)> for Extension {
    fn from(value: (H, Decorations)) -> Self {
        Self {
            handler: value.0.mk(),
            decos: value.1.into(),
            view: None,
        }
    }
}

impl<H: InputHandler, V: IntoView> From<(H, Decorations, V)> for Extension {
    fn from(value: (H, Decorations, V)) -> Self {
        Self {
            handler: value.0.mk(),
            decos: value.1.into(),
            view: Some(AnyView::new(value.2)),
        }
    }
}

impl<H: InputHandler> From<(H, Signal<Decorations, LocalStorage>)> for Extension {
    fn from((handler, decos): (H, Signal<Decorations, LocalStorage>)) -> Self {
        Self::new(handler.mk(), decos, None)
    }
}

impl<H: InputHandler, V: IntoView> From<(H, Signal<Decorations, LocalStorage>, V)> for Extension {
    fn from(value: (H, Signal<Decorations, LocalStorage>, V)) -> Self {
        Self {
            handler: value.0.mk(),
            decos: value.1,
            view: Some(AnyView::new(value.2)),
        }
    }
}

pub fn bar_cursors(buf: &Buffer) -> Decorations {
    let mut all = Decorations::default();
    for cursor in buf.selection().cursors() {
        let block = cursor.block(buf.text());
        if cursor.anchor() == block {
            all.add((block..block).into(), Style::Bar);
        } else {
            all.add(
                Cursor::new(cursor.anchor(), block).range(),
                Style::Selection,
            );
        }
    }
    all
}

pub fn block_cursors(buf: &Buffer) -> Decorations {
    let mut all = Decorations::default();
    for cursor in buf.selection().cursors() {
        let block = Cursor::point(cursor.block(buf.text()), buf.text()).range();
        if cursor.range() != block {
            all.add(cursor.range(), Style::Selection);
        }
        all.add(block, Style::Block);
    }
    all
}
