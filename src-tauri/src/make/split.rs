use super::clean::{self, Pixels};
use super::engine::{pick, Order, Vision};
use super::job::{alone, any_seed, seen, Room, BROKEN, LARGE, SMALL};
use super::setup::Bench;
use super::watch::Watch;
use super::{fitted, text, Ask, Kind, Made, What};
use crate::ports::secrets::SecretPort;
use crate::shelf::add::{made, New};
use crate::shelf::Asset;

const NO_CUTTER: &str = "Taking a picture apart needs the models for pictures on this computer. They are in Settings, under AI models.";
const NO_FRONT: &str = "Nothing in it can be told from what is behind it. It needs one thing that stands clearly in front, all of it inside the picture.";
const OPEN: &str = "It is cut out already. Take a whole picture, with what is behind the thing.";
const MOST_NAME: usize = 80;

// A picture taken apart, so that a camera can move through it.
pub struct Halves {
    // What stood in front, cut out and still at its place: as large as the picture was.
    pub front: Asset,
    // The place as it looks without it.
    pub back: Asset,
}

fn told(thing: &str) -> String {
    format!("Take {thing} out of this picture. Everything else stays exactly as it is and exactly where it is: the same place, the same light and shadows, colours, sharpness and camera. Where {thing} was, one sees what lies behind.")
}

// `thing` says in a few words what stands in front.
pub fn split(
    b: &Bench,
    secrets: &dyn SecretPort,
    id: &str,
    thing: &str,
    w: &Watch,
) -> Result<Halves, String> {
    let thing = thing.trim().trim_end_matches('.');
    if thing.is_empty() || thing.chars().count() > MOST_NAME {
        return Err(
            "Say in a few words what stands in front, such as \"the man in the hat\".".into(),
        );
    }
    text::refuse::check(thing)?;
    let engine = pick(b, secrets, What::Picture)?;
    let vision = Vision::new(&b.folder()).ok_or(NO_CUTTER)?;
    let _own = alone(b)?;
    let _beside = w.beside(b.takes.clone());
    w.check()?;
    let whole = seen(id)?.small(LARGE);
    if whole.open() {
        return Err(OPEN.into());
    }
    let room = Room::new()?;
    w.say("Cutting it out", 0.0);
    let front = vision.cut(&whole.png(), room.path(), &w.within(0.0, 0.1))?;
    let front = front.sized([whole.w, whole.h]);
    if !clean::good(&front) {
        return Err(NO_FRONT.into());
    }
    let seed = any_seed();
    let order = Order {
        text: &told(thing),
        size: fitted([whole.w as u32, whole.h as u32]),
        seed,
        like: &[whole.png()],
        clear: false,
        tile: false,
        room: room.path(),
    };
    let png = engine.make(&order, &w.within(0.1, 0.96))?;
    let painted = Pixels::read(&png).ok_or(BROKEN)?;
    let back = clean::healed(&whole, &front, &painted);
    w.check()?;
    let kept = |say: String, kind: Kind, p: &Pixels, by: &str| {
        let ask = Ask {
            say,
            kind,
            like: vec![id.into()],
            seed: engine.seeded().then_some(seed),
            ..Ask::default()
        };
        let new = New {
            name: ask.name(),
            made: Made { ask, by: by.into() },
            bytes: &p.png(),
            size: [p.w, p.h],
            small: p.small(SMALL).png(),
            first: None,
        };
        made(&b.shelf, new)
    };
    Ok(Halves {
        front: kept(thing.into(), Kind::Object, &front, "BiRefNet")?,
        back: kept(format!("Behind {thing}"), Kind::Photo, &back, engine.name())?,
    })
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
