use super::alone::window_dims;
use crate::edit::art::part::film::Film;
use crate::edit::object::Of;
use crate::export::gpu::frame::{cover_rect, Form, FrameIn, LooksIn, ShapeIn};
use crate::export::looks::core::films::CutOut;
use crate::export::looks::gpu::shapes::Lay;
use crate::export::looks::plan::numbers::{row, ROWS, U};
use crate::export::looks::plan::only::Shape;
use crate::export::types::RectF;

// Lengths are in pixels of a picture this high.
const HIGH: f32 = 1080.0;
const SHEET: u32 = 1920;

// Where the shapes of a frame's objects belong, in the order of its plan: those its looks are for, and those its
// drawings cut out.
pub fn lays(f: &FrameIn, l: &LooksIn) -> [Vec<Option<Lay>>; 2] {
    let shapes = l.plan.shapes.iter().zip(l.shapes);
    let cuts = l.plan.cuts.iter().zip(l.cuts);
    let cut = |c: &CutOut| Shape {
        object: String::new(),
        of: if c.film == Film::Cam {
            Of::Cam
        } else {
            Of::Screen
        },
        soft: 0.0,
        grow: 0.0,
        reach: 0.0,
    };
    let shapes = shapes.map(|(s, seen)| lay(f, s, seen.as_ref()?, false));
    let cuts = cuts.map(|(c, seen)| lay(f, &cut(c), seen.as_ref()?, true));
    [shapes.collect(), cuts.collect()]
}

// `whole`: over all of its picture, and not where that lies in the finished one.
fn lay(f: &FrameIn, s: &Shape, seen: &ShapeIn, whole: bool) -> Option<Lay> {
    let mut u = U([[0.0; 4]; ROWS]);
    let film = match s.of {
        Of::Screen => (f.screen.w, f.screen.h),
        Of::Cam => f.webcam.map(|w| (w.w, w.h))?,
    };
    let (fw, fh) = (film.0.max(1) as f32, film.1.max(1) as f32);
    // Finely where the shape is a formula. A sheet of points has no more to give than its own size.
    let fine = match seen.form {
        Form::Box { .. } => window_dims(film, 0),
        Form::Sheet { .. } => at_most(film, SHEET),
    };
    let all = |(w, h): (u32, u32)| RectF {
        x: 0.0,
        y: 0.0,
        w: w as f32,
        h: h as f32,
    };
    let (shown, panel) = match s.of {
        Of::Screen => (f.scene.src, all(fine)),
        Of::Cam if whole => (all(film), all(fine)),
        Of::Cam => {
            let r = f.scene.camera.rect;
            (cover_rect(film, (r.w, r.h)), r)
        }
    };
    let k = HIGH / fh;
    let (kx, ky) = (shown.w / panel.w.max(1.0), shown.h / panel.h.max(1.0));
    let r = &mut u.0;
    r[row::INV] = [kx * k, 0.0, (shown.x - panel.x * kx) * k, 0.0];
    r[row::INV + 1] = [0.0, ky * k, (shown.y - panel.y * ky) * k, 0.0];
    r[row::INV + 2] = [0.0, 0.0, 1.0, 0.0];
    r[row::RECT2] = [0.0, 0.0, fw * k, HIGH];
    r[row::KNOB] = [s.soft, s.grow, seen.there, 0.0];
    r[row::TINT][2] = s.reach;
    let in_panel = s.of == Of::Cam && !whole;
    if in_panel {
        let c = &f.scene.camera;
        let half = [panel.w / 2.0, panel.h / 2.0];
        r[row::KNOB][3] = 1.0;
        r[row::LOOK] = [panel.x + half[0], panel.y + half[1], half[0], half[1]];
        r[row::TINT] = [c.radius.min(half[0]).min(half[1]), c.alpha, s.reach, 0.0];
    }
    let sheet = match &seen.form {
        Form::Box { rect, round } => {
            let [x, y, w, h] = *rect;
            r[row::RECT] = [x * fw * k, y * HIGH, (x + w) * fw * k, (y + h) * HIGH];
            r[row::RECT2][0] = *round;
            r[row::RECT2][1] = 1.0;
            None
        }
        Form::Sheet { key, size, px } => Some((*key, *size, px.clone())),
    };
    Some(Lay {
        u: Box::new(u),
        sheet,
        on_window: (!in_panel).then_some(fine),
    })
}

fn at_most((w, h): (u32, u32), most: u32) -> (u32, u32) {
    let k = (most as f32 / w.max(h) as f32).min(1.0);
    let of = |v: u32| ((v as f32 * k).round() as u32).max(2);
    (of(w), of(h))
}

#[cfg(test)]
#[path = "shapes_tests.rs"]
mod tests;
