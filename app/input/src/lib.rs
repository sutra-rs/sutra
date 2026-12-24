use sutra_engine::{Buffer, Cursor};
use sutra_zurich::{
    bus::{Event, Flow, InputHandler},
    chords::Chord,
};
use zgui::vocab::Deletion;

use crate::keymap::{Keymap, Step};

#[cfg(feature = "helix")]
pub mod helix;
pub mod keymap;

pub trait Bindings: 'static {
    type Command: Clone;

    fn keymap(&self) -> Option<&Keymap<Self::Command>>;

    fn execute(&mut self, cmd: Self::Command, buf: &mut Buffer) -> Flow;

    fn fallback(&mut self, _event: Event<'_>, _buf: &mut Buffer) -> Flow {
        Flow::Pass
    }
}

pub enum Press {
    Done,
    Wait,
    Miss,
}

pub trait Layer: 'static {
    fn press(&mut self, keys: &[Chord], buf: &mut Buffer) -> Press;
    fn fallback(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow;

    fn or<L: Layer>(self, next: L) -> Layered<Self, L>
    where
        Self: Sized,
    {
        Layered(self, next)
    }
}

impl<B: Bindings> Layer for B {
    fn press(&mut self, keys: &[Chord], buf: &mut Buffer) -> Press {
        let Some(keymap) = self.keymap() else {
            return Press::Miss;
        };
        match keymap.step(keys) {
            Step::Run(cmd) => {
                let cmd = cmd.clone();
                match self.execute(cmd, buf) {
                    Flow::Consume => Press::Done,
                    Flow::Pass => Press::Miss,
                }
            }
            Step::Wait => Press::Wait,
            Step::Miss => Press::Miss,
        }
    }

    fn fallback(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        Bindings::fallback(self, event, buf)
    }
}

pub struct Layered<A, B>(A, B);

impl<A: Layer, B: Layer> Layer for Layered<A, B> {
    fn press(&mut self, keys: &[Chord], buf: &mut Buffer) -> Press {
        match self.0.press(keys, buf) {
            Press::Miss => self.1.press(keys, buf),
            press => press,
        }
    }

    fn fallback(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        match self.0.fallback(event, buf) {
            Flow::Consume => Flow::Consume,
            Flow::Pass => self.1.fallback(event, buf),
        }
    }
}

pub struct Keyed<L> {
    layer: L,
    pending: Vec<Chord>,
}

impl<L: Layer> InputHandler for Keyed<L> {
    fn handle(&mut self, event: Event<'_>, buf: &mut Buffer) -> Flow {
        let Event::Key(chord) = event else {
            self.pending.clear();
            return self.layer.fallback(event, buf);
        };
        self.record(buf, chord)
    }
}

impl<L: Layer> Keyed<L> {
    pub fn new(layer: L) -> Self {
        Self {
            layer,
            pending: Vec::new(),
        }
    }

    pub fn record(&mut self, buf: &mut Buffer, chord: &Chord) -> Flow {
        self.pending.push(chord.clone());
        let press = self.layer.press(&self.pending, buf);
        if matches!(press, Press::Wait) {
            return Flow::Consume;
        }
        let in_sequence = self.pending.len() > 1;
        self.pending.clear();
        match press {
            Press::Miss if !in_sequence => self.layer.fallback(Event::Key(chord), buf),
            _ => Flow::Consume,
        }
    }
}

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
