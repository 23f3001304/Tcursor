use crate::shoot::page::thing::Thing;
use crate::shoot::run::stage::View;

// What can be seen of a window. Reading only: nothing in here changes anything. Places are pixels of the screen.
pub trait WindowPort {
    // Left, top, width and height of what is recorded.
    fn bounds(&mut self) -> Result<[f32; 4], String>;

    // The program it belongs to, in small letters, such as "notepad.exe".
    fn program(&mut self) -> String;

    fn title(&mut self) -> String;

    fn parts(&mut self) -> Result<Vec<Thing>, String>;

    // The part at a place, or nothing when the place belongs to no part.
    fn at(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>;

    fn again(&mut self, id: u32) -> Result<Option<Thing>, String>;

    // Whether the part lies on top there, or something inside of it.
    fn holds(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>;

    fn focus(&mut self) -> Result<Option<Thing>, String>;

    // Whether the window has the keys.
    fn front(&mut self) -> bool;

    // Whether a press there goes to this program and to no other.
    fn ours(&mut self, at: [f32; 2]) -> bool;

    // The picture, or a part of it from 0 to 1.
    fn picture(&mut self, part: Option<[f32; 4]>) -> Result<View, String>;
}

// The real pointer and the real keys.
pub trait HandPort {
    // Brings the window to the front.
    fn raise(&mut self);

    fn pointer(&mut self) -> [f32; 2];

    // Whether the person holds Esc down.
    fn person(&mut self) -> bool;

    fn go(&mut self, to: [f32; 2]) -> Result<(), String>;

    fn button(&mut self, down: bool) -> Result<(), String>;

    // In pixels, more of the page below when it is above 0.
    fn wheel(&mut self, down: f32) -> Result<(), String>;

    fn letter(&mut self, c: char) -> Result<(), String>;

    fn key(&mut self, name: &str) -> Result<(), String>;

    // Lets a sixtieth of a second pass.
    fn wait(&mut self);
}
