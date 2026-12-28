use crate::chord::Chord;
use zgui::vocab::Deletion;
use zurich_engine::Buffer;

#[derive(Clone, Copy)]
pub enum Event<'a> {
    Key(&'a Chord),
    Compose(&'a str),
    Text(&'a str),
    Delete(Deletion),
    Press { at: usize },
}

pub enum Flow {
    Consume,
    Pass,
}

pub trait InputHandler: 'static {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow;

    fn or<H: InputHandler>(self, next: H) -> Or<Self, H>
    where
        Self: Sized,
    {
        Or(self, next)
    }

    fn mk(self) -> Box<Self>
    where
        Self: Sized,
    {
        Box::new(self)
    }
}

pub struct Or<A, B>(A, B);

impl<A: InputHandler, B: InputHandler> InputHandler for Or<A, B> {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        match self.0.handle(event, buf) {
            Flow::Consume => Flow::Consume,
            Flow::Pass => self.1.handle(event, buf),
        }
    }
}

impl<H: InputHandler + ?Sized> InputHandler for Box<H> {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        (**self).handle(event, buf)
    }
}
