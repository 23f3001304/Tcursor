use crate::shoot::page::thing::Thing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    Move,
    Down,
    Up,
}

// What the local model looks at. INVARIANT: such a picture never leaves this computer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub jpeg: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pulse {
    // The picture may be another one than before.
    pub moved: bool,
    // Something is under way that will come to an end.
    pub busy: bool,
}

// Where the steps are played: a page in TCursor's browser, a window on the desktop, or a stand-in for tests.
// Places are points of the picture, from its upper left corner.
pub trait Stage {
    fn size(&self) -> [f32; 2];

    // All there is, also what is not scrolled to.
    fn things(&mut self) -> Result<Vec<Thing>, String>;

    // What is on top there.
    fn under(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>;

    // Where the pointer is before the first step, when it is a real one.
    fn pointer(&mut self) -> Option<[f32; 2]> {
        None
    }

    // The thing as it is now, or nothing when it is gone.
    fn again(&mut self, id: u32) -> Result<Option<Thing>, String>;

    // Whether a press there reaches the thing.
    fn reaches(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>;

    // What has the keys.
    fn focus(&mut self) -> Result<Option<Thing>, String>;

    // The part of the picture in which the thing is scrolled, when that is not the whole.
    fn scroller(&mut self, _id: u32) -> Result<Option<[f32; 4]>, String> {
        Ok(None)
    }

    // The first words that can be seen, and the title.
    fn words(&mut self) -> Result<(String, String), String>;

    // The picture, or a part of it, from 0 to 1.
    fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String>;

    fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String>;

    fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String>;

    fn letter(&mut self, c: char) -> Result<(), String>;

    fn key(&mut self, name: &str) -> Result<(), String>;

    fn open(&mut self, address: &str) -> Result<(), String>;

    // Lets a sixtieth of a second pass.
    fn pass(&mut self) -> Result<Pulse, String>;

    // Where it wanted to go and was held back since it was last asked.
    fn turned_away(&mut self) -> Option<String> {
        None
    }
}
