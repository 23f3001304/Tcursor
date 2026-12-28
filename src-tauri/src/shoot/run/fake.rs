use super::stage::{Pulse, Stage, Touch, View};
use crate::shoot::page::thing::{Field, Sort, Thing};

type Then = Box<dyn FnMut(&mut Page, u32)>;

// A page that is only a list of things, for tests.
#[derive(Default)]
pub struct Page {
    pub things: Vec<Thing>,
    pub scrolled: f32,
    pub focus: Option<u32>,
    pub pressed: Vec<u32>,
    pub keys: Vec<String>,
    pub opened: Vec<String>,
    pub path: Vec<([f32; 2], Touch)>,
    pub words: String,
    pub away: Option<String>,
    // Counts up when the picture changes.
    pub picture: u8,
    pub views: usize,
}

pub struct FakeStage {
    pub page: Page,
    pub then: Then,
}

pub fn thing(id: u32, name: &str, sort: Sort, at: [f32; 4]) -> Thing {
    Thing {
        id,
        name: name.into(),
        sort,
        at,
        field: (sort == Sort::Field).then(|| Field {
            called: name.into(),
            ..Field::default()
        }),
        ..Thing::default()
    }
}

impl FakeStage {
    // `then` is what the page does when a thing is pressed.
    pub fn new(things: Vec<Thing>, then: impl FnMut(&mut Page, u32) + 'static) -> Self {
        Self {
            page: Page {
                things,
                ..Page::default()
            },
            then: Box::new(then),
        }
    }
}

impl Page {
    fn now(&self, t: &Thing) -> Thing {
        let mut t = t.clone();
        t.at[1] -= self.scrolled;
        t
    }

    fn top(&self, at: [f32; 2]) -> Option<Thing> {
        self.things
            .iter()
            .rev()
            .map(|t| self.now(t))
            .find(|t| t.holds(at))
    }
}

impl Stage for FakeStage {
    fn size(&self) -> [f32; 2] {
        [1280.0, 720.0]
    }

    fn things(&mut self) -> Result<Vec<Thing>, String> {
        Ok(self.page.things.iter().map(|t| self.page.now(t)).collect())
    }

    fn under(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String> {
        Ok(self.page.top(at))
    }

    fn again(&mut self, id: u32) -> Result<Option<Thing>, String> {
        Ok(self.things()?.into_iter().find(|t| t.id == id))
    }

    fn reaches(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String> {
        Ok(self.page.top(at).is_some_and(|t| t.id == id))
    }

    fn focus(&mut self) -> Result<Option<Thing>, String> {
        self.page.focus.map_or(Ok(None), |id| self.again(id))
    }

    fn words(&mut self) -> Result<(String, String), String> {
        Ok((String::new(), self.page.words.clone()))
    }

    fn view(&mut self, _part: Option<[f32; 4]>) -> Result<View, String> {
        self.page.views += 1;
        Ok(View {
            jpeg: vec![self.page.picture],
            w: 1280,
            h: 720,
        })
    }

    fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String> {
        self.page.path.push((at, how));
        if how == Touch::Down {
            if let Some(t) = self.page.top(at) {
                self.page.pressed.push(t.id);
                self.page.focus = t.field.is_some().then_some(t.id);
                (self.then)(&mut self.page, t.id);
            }
        }
        Ok(())
    }

    fn wheel(&mut self, _at: [f32; 2], down: f32) -> Result<(), String> {
        self.page.scrolled = (self.page.scrolled + down).clamp(0.0, 3000.0);
        Ok(())
    }

    fn letter(&mut self, c: char) -> Result<(), String> {
        let focus = self.page.focus;
        let has = self.page.things.iter_mut().find(|t| Some(t.id) == focus);
        if let Some(f) = has.and_then(|t| t.field.as_mut()) {
            f.holds.push(c);
        }
        self.page.keys.push(c.to_string());
        Ok(())
    }

    fn key(&mut self, name: &str) -> Result<(), String> {
        self.page.keys.push(name.into());
        Ok(())
    }

    fn open(&mut self, address: &str) -> Result<(), String> {
        self.page.opened.push(address.into());
        Ok(())
    }

    fn pass(&mut self) -> Result<Pulse, String> {
        Ok(Pulse::default())
    }

    fn turned_away(&mut self) -> Option<String> {
        self.page.away.take()
    }
}
