pub mod clicks;
mod draft;
#[cfg(test)]
pub(crate) mod given;
pub mod haze;
pub mod live;
pub mod near;
pub mod numbers;
mod seen;
mod spoken;
pub mod told;
mod window;
mod written;

use crate::edit::art::part::film::Film;
use crate::edit::look::Look;
use crate::export::looks::catalog::Place;
use crate::export::looks::core::space::{mix, mix2, times, P2};
use crate::export::looks::core::units::View;
use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::ink::pen::{Ink, Page};
use crate::export::looks::made::time::memory::Keeps;
use crate::export::looks::made::{reads_stills, reads_window, GLASS, MADE};
use crate::export::looks::shaders;
use draft::Draft;
use live::live_at;
use numbers::{pull_in, Geo, Role, U};
use std::sync::Arc;
use told::{Moment, Told};
use window::apart::apart;
use window::order::{draw, weights, Cast};

// One pass over the picture. Every pass reads the picture the one before it left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draw {
    // Wallpaper, shadow and window, drawn anew in their new place.
    Scene,
    // A short dissolve between the picture as the recording has it and the one drawn anew.
    Join,
    // The webcam goes on top of everything that happens to the window.
    Camera,
    // The pointer, painted on the window's own picture.
    Hand,
    // The shape drawn last becomes the window's own picture, so the next shape holds it.
    Keep,
    Fx {
        fx: &'static str,
        dabs: &'static str,
        many: u32,
    },
    Mesh {
        mesh: &'static str,
        verts: u32,
        count: u32,
    },
}

pub struct Step {
    pub draw: Draw,
    pub u: Box<U>,
    pub ink: Option<Ink>,
    // The code of a written effect.
    pub own: Option<Arc<Own>>,
    // This pass joins the picture from before the change with the one after it.
    pub two: bool,
    // This pass draws a shape that stands inside another one, apart from the frame's own picture.
    pub inner: bool,
    // This pass draws the pointer, also while an effect has faded it out: nobody else may draw it then.
    pub pen: bool,
    // What a written effect hands on from part to part, and from picture to picture.
    pub keeps: Keeps,
}

impl Step {
    fn new(draw: Draw, u: U, role: Role) -> Step {
        Step {
            draw,
            u: Box::new(u),
            ink: None,
            own: None,
            two: false,
            inner: role.inner,
            pen: role.pen,
            keeps: Keeps::default(),
        }
    }

    fn shapes(&self) -> bool {
        matches!(self.draw, Draw::Mesh { .. })
    }
}

#[derive(Default)]
pub struct Plan {
    pub steps: Vec<Step>,
    // The window is needed as a picture of its own.
    pub window: bool,
    // The pointer is part of the steps and must not be drawn again on top.
    pub hand: bool,
    // The wallpaper is a moving sea, or several, each over the one before it.
    pub seas: Vec<Box<U>>,
    pub stills: Vec<u32>,
    // The webcam is needed as a picture of its own.
    pub face: bool,
    // Where the live change-over starts on the output clock.
    pub cut: Option<u32>,
}

// More stills than this do not fit on the card next to each other. Looks beyond them share the first.
const STILLS: usize = 16;

fn on_clip(t: &Told) -> bool {
    !matches!(t.place(), Place::Cut | Place::Light | Place::Words)
}

fn geo(m: &Moment, told: &[Told]) -> Geo {
    let units = m.units();
    let view = View::of(m.cam);
    let pointer = units.from_px([m.cur.x, m.cur.y]);
    let blur = told.iter().find(|t| t.place() == Place::Blur);
    let was = blur.zip(m.was).map(|(t, (cam, cur))| {
        let open = (0.003 + 0.016 * t.live.look.strength) / m.dt.max(0.001);
        let (then, at) = (View::of(cam), units.from_px([cur.x, cur.y]));
        let old = View {
            zoom: mix(view.zoom, then.zoom, open),
            cx: mix(view.cx, then.cx, open),
            cy: mix(view.cy, then.cy, open),
        };
        let on = t.o.pick("on");
        let old = if on == 2 { view } else { old };
        let at: P2 = if on == 1 {
            pointer
        } else {
            mix2(pointer, at, open)
        };
        (old, at)
    });
    Geo {
        units,
        view,
        pointer,
        was,
        secs: m.out_ms as f32 / 1000.0,
    }
}

// There is one shutter: of several motion blurs only the strongest is on.
fn one_shutter(told: &mut Vec<Told>) {
    let much = |t: &Told| t.live.look.strength * t.show();
    let blurs = told.iter().filter(|t| t.place() == Place::Blur);
    let most = blurs.map(much).fold(0.0, f32::max);
    let mut found = false;
    told.retain(|t| {
        let out = t.place() == Place::Blur && (found || much(t) < most);
        found |= t.place() == Place::Blur && !out;
        !out
    });
}

// When the window flies away, what is pinned to it gathers around its middle. Clicks that stay on the
// window inside the shape are left where they are.
fn follow(told: &mut [Told], win: P2) {
    let loose = |t: &&&Told| t.live.gear.loose && t.place() == Place::Depth;
    let c = Cast::of(told, win.map(|v| v / 2.0), 1.0);
    let k = weights(&c.takes());
    let shapes = c.shapes.iter().zip(k).filter(|(t, _)| loose(t));
    let away = shapes.map(|(_, k)| k).fold(0.0, f32::max);
    let away = if c.rest.iter().any(|t| loose(&t)) {
        1.0
    } else {
        away
    };
    let held = c.shapes.iter().any(|t| t.place() == Place::Depth);
    if away > 0.0 {
        for t in told.iter_mut().filter(|t| t.place() != Place::Depth) {
            if !(held && t.is_shape()) {
                pull_in(t, win, away);
            }
        }
    }
}

// The stills of all looks in one list, and for each look where its own are.
fn stills(told: &mut [Told]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    for t in told.iter_mut() {
        let own = match t.moments.is_empty() {
            true => &t.live.look.stills,
            false => &t.moments,
        };
        if own.is_empty() {
            continue;
        }
        let there = all.windows(own.len()).position(|w| w == own.as_slice());
        let room = all.len() + own.len() <= STILLS;
        let at = there.unwrap_or(if room { all.len() } else { 0 });
        if there.is_none() && room {
            all.extend(own);
        }
        t.stills = [at, own.len()];
    }
    told.iter_mut().for_each(|t| t.last = all.len() + 1);
    all
}

// The passes for one output frame, or nothing when no look is on. `before` asks for the picture a
// change-over leaves: only what happens on the window, without the change itself.
pub fn plan(m: &Moment, looks: &[Look], before: bool) -> Option<Plan> {
    let alpha = m.scene.screen.alpha.clamp(0.0, 1.0);
    let there = alpha >= 0.001;
    let units = m.units();
    let live = live_at(looks, m.out_ms, m.all_ms).into_iter();
    let mut told: Vec<Told> = live.map(|l| Told::of(l, m, units)).collect();
    told.retain(|t| {
        let wall = t.live.gear.behind || t.state.sea.is_some();
        (there || !on_clip(t)) && (!before || on_clip(t) || wall)
    });
    if told.is_empty() && !before {
        return None;
    }
    one_shutter(&mut told);
    follow(&mut told, units.win);
    apart(&mut told, units.win[0]);
    let stills = stills(&mut told);
    let cast = Cast::of(&told, units.win.map(|v| v / 2.0), alpha);
    let (geo, all) = (geo(m, &told), cast.shared());
    let k = geo.units.out[0].min(geo.units.out[1]) as f64 / 1080.0;
    let small = [[1.0 / k, 0.0, 0.0], [0.0, 1.0 / k, 0.0], [0.0, 0.0, 1.0]];
    let on_window = times(&small, &units.plane(&all.pose, geo.view));
    let mut d = Draft {
        page: Page::of(units.out, on_window),
        geo,
        all,
        steps: Vec::new(),
    };
    draw(&mut d, &cast, before, m.webcam);
    let section = |s: &Step| match s.draw {
        Draw::Mesh {
            mesh: MADE | GLASS, ..
        } => s.own.as_deref().is_some_and(reads_window),
        Draw::Scene | Draw::Mesh { .. } => !s.two,
        Draw::Fx { fx, .. } => {
            shaders::reads_window(fx) || s.own.as_deref().is_some_and(reads_stills)
        }
        _ => false,
    };
    let clip = |t: &Told| t.place() == Place::Cut;
    // Only what is drawn in this frame counts: before a change-over there are no drawings.
    let shows = |t: &Told| !before && !t.shows.is_empty();
    let face = |t: &Told| !before && t.shows.contains(&Film::Cam);
    let seas = told.iter().filter(|t| t.state.sea.is_some());
    let seas: Vec<_> = seas.collect();
    let whole = seas.iter().rposition(|t| t.show() >= 1.0).unwrap_or(0);
    let seas = seas[whole..].iter();
    Some(Plan {
        window: d.steps.iter().any(section) || told.iter().any(shows),
        face: m.face.is_some() && told.iter().any(face),
        hand: d.steps.iter().any(|s| s.pen),
        seas: seas.map(|t| Box::new(numbers::sea(&d.geo, t))).collect(),
        cut: told.iter().find(|t| clip(t)).map(|t| t.live.look.start_ms),
        steps: d.steps,
        stills,
    })
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "texts_tests.rs"]
mod texts_tests;
