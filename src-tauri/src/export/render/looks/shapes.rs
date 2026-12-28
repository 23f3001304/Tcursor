use crate::edit::art::part::film::Film;
use crate::edit::object::{Kind, Object};
use crate::export::gpu::frame::{Form, ShapeIn};
use crate::export::looks::core::films::CutOut;
use crate::export::looks::plan::only::{Known, Shape};
use crate::export::render::FrameRenderer;
use crate::objects::film::{Seen, ShapeFilm};
use crate::objects::{file, mark};
use crate::session::paths::ProjectPaths;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const FADE_MS: f32 = 200.0;

// As many moments of one object as a frame may show at once.
const LAST: usize = 3;

// One object's film while it is in use, and the pictures of it that were shown last.
struct Open {
    film: ShapeFilm,
    last: Vec<(usize, Option<Form>)>,
}

// The objects of the project and their shapes, on the recording's own clock.
#[derive(Default)]
pub struct Shapes {
    pub folder: PathBuf,
    pub all_ms: u32,
    known: Vec<Known>,
    open: HashMap<u64, Option<Open>>,
}

impl Shapes {
    pub fn new(paths: &ProjectPaths, all_ms: u32, objects: Vec<Object>) -> Shapes {
        let mut own = Shapes {
            folder: paths.folder.clone(),
            all_ms,
            ..Shapes::default()
        };
        own.change(objects);
        own
    }

    // A shape that was not found yet may be there by now.
    pub fn change(&mut self, objects: Vec<Object>) {
        self.open.retain(|_, o| o.is_some());
        let all = objects.into_iter().map(|object| {
            let found = self.open(&object).as_ref().map(|o| o.film.head.around);
            let around = found.or(object.rect).unwrap_or([0.0, 0.0, 1.0, 1.0]);
            Known { object, around }
        });
        self.known = all.collect();
    }

    // A shape that is found while the project is open is there from the next picture on.
    pub fn renew(&mut self) {
        if self.open.values().any(Option::is_none) {
            let all = std::mem::take(&mut self.known).into_iter();
            self.change(all.map(|k| k.object).collect());
        }
    }

    pub fn known(&self) -> &[Known] {
        &self.known
    }

    fn open(&mut self, o: &Object) -> &mut Option<Open> {
        let paths = ProjectPaths {
            folder: self.folder.clone(),
        };
        self.open.entry(mark(o)).or_insert_with(|| {
            let film = ShapeFilm::open(&file(&paths, o))?;
            let last = Vec::new();
            Some(Open { film, last })
        })
    }

    pub fn at(&mut self, id: &str, ms: u32) -> Option<ShapeIn> {
        let o = self.known.iter().find(|k| k.object.id == id)?;
        let o = o.object.clone();
        let there = there(&o, ms, self.all_ms);
        if there <= 0.0 {
            return None;
        }
        let form = match self.open(&o) {
            Some(f) => f.at(mark(&o), ms)?,
            // A box is there without having been looked for.
            None if o.kind == Kind::Box => Form::Box {
                rect: o.rect?,
                round: 0.0,
            },
            None => return None,
        };
        let form = match form {
            Form::Box { rect, .. } => Form::Box {
                rect,
                round: o.round,
            },
            form => form,
        };
        Some(ShapeIn { form, there })
    }
}

impl Open {
    fn at(&mut self, key: u64, ms: u32) -> Option<Form> {
        let nth = self.film.nth(ms).unwrap_or(0);
        if let Some((_, form)) = self.last.iter().find(|(n, _)| *n == nth) {
            return form.clone();
        }
        let form = match self.film.picture(nth)? {
            Seen::Nothing => None,
            Seen::Box(rect) => Some(Form::Box { rect, round: 0.0 }),
            Seen::Sheet(px) => Some(Form::Sheet {
                key: (key, nth as u32),
                size: self.film.head.size,
                px: Arc::new(px),
            }),
        };
        if self.last.len() == LAST {
            self.last.remove(0);
        }
        self.last.push((nth, form.clone()));
        form
    }
}

// An object comes and goes softly at the ends of its time, but not at the ends of the recording.
fn there(o: &Object, ms: u32, all_ms: u32) -> f32 {
    if ms < o.start_ms || (ms >= o.end_ms && o.end_ms < all_ms) {
        return 0.0;
    }
    let come = match o.start_ms {
        0 => 1.0,
        start => (ms - start) as f32 / FADE_MS,
    };
    let go = match o.end_ms >= all_ms {
        true => 1.0,
        false => (o.end_ms - ms) as f32 / FADE_MS,
    };
    come.min(go).clamp(0.0, 1.0)
}

// `film` is the moment of the recording, or none in a scene, which shows nothing of it.
impl FrameRenderer {
    pub(super) fn shapes_of(
        &mut self,
        wanted: &[Shape],
        film: Option<u32>,
    ) -> Vec<Option<ShapeIn>> {
        let shapes = &mut self.looks.shapes;
        let all = wanted.iter().map(|s| shapes.at(&s.object, film?));
        all.collect()
    }

    // A drawing that shows a moment of the recording shows the object as it was then.
    pub(super) fn cuts_of(&mut self, wanted: &[CutOut], film: Option<u32>) -> Vec<Option<ShapeIn>> {
        let shapes = &mut self.looks.shapes;
        let all = wanted.iter().map(|c| {
            let ms = match c.film {
                Film::Moment(ms) => Some(ms),
                _ => film,
            };
            shapes.at(&c.object, ms?)
        });
        all.collect()
    }
}

#[cfg(test)]
#[path = "shapes_tests.rs"]
mod tests;
