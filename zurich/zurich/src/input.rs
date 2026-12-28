use zgui::vocab::Deletion;
use zurich_engine::{Buffer, Cursor};

use crate::bus::{Event, Flow, InputHandler};

#[derive(Default, Debug, Clone, Copy)]
pub struct Mouse {}

impl Mouse {
    pub fn new() -> Self {
        Self {}
    }
}

impl InputHandler for Mouse {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        if let Event::Press { at } = event {
            let text = buf.text().clone();
            buf.selection_mut().set(Cursor::point(at, &text));
            Flow::Consume
        } else {
            Flow::Pass
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Typing {}

impl Typing {
    pub fn new() -> Self {
        Self {}
    }
}

impl InputHandler for Typing {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        match event {
            Event::Text(text) => buf.insert(text),
            Event::Delete(Deletion::Backward) => buf.delete_backwards(),
            Event::Delete(Deletion::Forward) => buf.delete_forwards(),
            _ => return Flow::Pass,
        }
        Flow::Consume
    }
}
