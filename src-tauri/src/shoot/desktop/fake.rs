use super::window::Window;
use crate::ports::window::{HandPort, WindowPort};
use crate::shoot::page::thing::{Sort, Thing};
use crate::shoot::run::fake::thing;
use crate::shoot::run::stage::View;
use std::cell::RefCell;
use std::rc::Rc;

pub const START: u32 = 1;
pub const NAME: u32 = 2;

// The window and the desktop around it, as far as a demo notices them.
#[derive(Default)]
pub struct Desk {
    pub program: String,
    pub parts: Vec<Thing>,
    pub place: [f32; 4],
    pub pointer: [f32; 2],
    pub way: Vec<[f32; 2]>,
    pub pressed: Vec<u32>,
    pub typed: String,
    pub down: bool,
    pub front: bool,
    // A window of another program lies here.
    pub lid: Option<[f32; 4]>,
    pub waits: u32,
    // What the person does after so many sixtieths of a second.
    pub then: Option<(u32, fn(&mut Desk))>,
    pub esc: bool,
    pub raised: bool,
}

#[derive(Clone)]
pub struct Both(pub Rc<RefCell<Desk>>);

pub fn desk() -> Both {
    // Twice as many pixels as points, somewhere on the screen.
    let place = [300.0, 200.0, 2560.0, 1440.0];
    let at = |x: f32, y: f32, w: f32, h: f32| [300.0 + x * 2.0, 200.0 + y * 2.0, w * 2.0, h * 2.0];
    Both(Rc::new(RefCell::new(Desk {
        program: "notepad.exe".into(),
        parts: vec![
            thing(START, "Start", Sort::Button, at(100.0, 100.0, 120.0, 40.0)),
            thing(NAME, "Name", Sort::Field, at(400.0, 300.0, 300.0, 40.0)),
        ],
        place,
        front: true,
        ..Desk::default()
    })))
}

pub fn holds([l, t, w, h]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (l..l + w).contains(&x) && (t..t + h).contains(&y)
}

impl WindowPort for Both {
    fn bounds(&mut self) -> Result<[f32; 4], String> {
        Ok(self.0.borrow().place)
    }
    fn program(&mut self) -> String {
        self.0.borrow().program.clone()
    }
    fn title(&mut self) -> String {
        String::new()
    }
    fn parts(&mut self) -> Result<Vec<Thing>, String> {
        Ok(self.0.borrow().parts.clone())
    }
    fn at(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String> {
        let d = self.0.borrow();
        Ok(d.parts.iter().find(|t| holds(t.at, at)).cloned())
    }
    fn again(&mut self, id: u32) -> Result<Option<Thing>, String> {
        Ok(self.0.borrow().parts.iter().find(|t| t.id == id).cloned())
    }
    fn holds(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String> {
        Ok(self.at(at)?.is_some_and(|t| t.id == id))
    }
    fn focus(&mut self) -> Result<Option<Thing>, String> {
        let last = self.0.borrow().pressed.last().copied();
        last.map_or(Ok(None), |id| self.again(id))
    }
    fn front(&mut self) -> bool {
        self.0.borrow().front
    }
    fn ours(&mut self, at: [f32; 2]) -> bool {
        !self.0.borrow().lid.is_some_and(|l| holds(l, at))
    }
    fn picture(&mut self, _: Option<[f32; 4]>) -> Result<View, String> {
        let jpeg = vec![self.0.borrow().pressed.len() as u8];
        Ok(View { jpeg, w: 1, h: 1 })
    }
}

impl HandPort for Both {
    fn raise(&mut self) {
        self.0.borrow_mut().raised = true;
    }
    fn pointer(&mut self) -> [f32; 2] {
        self.0.borrow().pointer
    }
    fn person(&mut self) -> bool {
        self.0.borrow().esc
    }
    fn go(&mut self, to: [f32; 2]) -> Result<(), String> {
        let mut d = self.0.borrow_mut();
        d.pointer = to.map(f32::round);
        d.way.push(to);
        Ok(())
    }
    fn button(&mut self, down: bool) -> Result<(), String> {
        let at = self.0.borrow().pointer;
        let hit = self.at(at)?;
        let mut d = self.0.borrow_mut();
        d.down = down;
        if let (true, Some(t)) = (down, hit) {
            d.pressed.push(t.id);
        }
        Ok(())
    }
    fn wheel(&mut self, _: f32) -> Result<(), String> {
        Ok(())
    }
    fn letter(&mut self, c: char) -> Result<(), String> {
        let mut d = self.0.borrow_mut();
        d.typed.push(c);
        let field = d.parts.iter_mut().find_map(|t| t.field.as_mut());
        field.unwrap().holds.push(c);
        Ok(())
    }
    fn key(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn wait(&mut self) {
        let mut d = self.0.borrow_mut();
        d.waits += 1;
        if let Some((_, f)) = d.then.filter(|t| t.0 == d.waits) {
            f(&mut d);
        }
    }
}

impl Both {
    pub fn window(&self) -> Result<Window, String> {
        Window::new(Box::new(self.clone()), Box::new(self.clone()))
    }
}
