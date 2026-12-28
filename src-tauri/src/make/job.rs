use super::clean::{self, Pixels};
use super::engine::{pick, Engine, Order, Vision};
use super::setup::Bench;
use super::watch::Watch;
use super::{text, Ask, Kind, Made, What};
use crate::ports::secrets::SecretPort;
use crate::shelf::add::{made, New};
use crate::shelf::{self, Asset, Image};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const ONE: &str = "Something is being made already. Wait until it is done, or stop it.";
pub(super) const BROKEN: &str = "What came back is no picture. Try again.";
// Large enough to see what it is like, and not more to work on than needed.
const LIKE_SIDE: usize = 1024;
// The light grey behind a thing that was cut out, for a program that knows no opacity.
const GROUND: u8 = 226;
pub(super) const LARGE: usize = 2400;
pub(super) const SMALL: usize = 320;
// Of the whole way to a 3D model, the picture for it takes about this much.
const PICTURE_PART: f32 = 0.2;

// INVARIANT: one at a time on this computer. The window and the program that an AI talks to are two
// programs, so the lock is a file, and the system opens it again when its program ends.
pub(super) fn alone(b: &Bench) -> Result<File, String> {
    let kept = |e: std::io::Error| format!("The folder of TCursor cannot be written: {e}");
    std::fs::create_dir_all(&b.own).map_err(kept)?;
    let lock = File::create(b.own.join("making.lock")).map_err(kept)?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => Err(ONE.into()),
        Err(TryLockError::Error(e)) => Err(kept(e)),
    }
}

pub fn busy(b: &Bench) -> bool {
    alone(b).is_err_and(|e| e == ONE)
}

// A folder for the files in between, gone afterwards.
pub struct Room(PathBuf);

impl Room {
    pub fn new() -> Result<Self, String> {
        static NTH: AtomicU32 = AtomicU32::new(0);
        let nth = NTH.fetch_add(1, Ordering::Relaxed);
        let name = format!("tcursor-making-{}-{nth}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        let made = std::fs::create_dir_all(&dir);
        made.map_err(|e| format!("There is no place for the files in between: {e}"))?;
        Ok(Self(dir))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn straight(of: &Image) -> Pixels {
    let plain = |c: &[u8]| {
        let a = c[3].max(1) as u32;
        let own = |v: u8| ((v as u32 * 255 + a / 2) / a).min(255) as u8;
        [own(c[0]), own(c[1]), own(c[2]), c[3]]
    };
    Pixels {
        w: of.size[0],
        h: of.size[1],
        data: of.data.chunks_exact(4).flat_map(plain).collect(),
    }
}

pub(super) fn seen(id: &str) -> Result<Pixels, String> {
    let image = shelf::image(id, 0.0).map(|(_, i)| straight(&i));
    image.ok_or_else(|| format!("There is no asset \"{id}\". It may have been removed."))
}

// What the new one should look like. A character is made after the first picture of it, so that it does
// not change a little each time.
fn likes(ask: &Ask) -> Result<Vec<Vec<u8>>, String> {
    let one = |id: &String| {
        let first = shelf::first(id).filter(|_| ask.kind == Kind::Character);
        let first = first.and_then(|png| Pixels::read(&png));
        let p = first.map_or_else(|| seen(id), Ok)?;
        Ok(p.small(LIKE_SIDE).on(GROUND).png())
    };
    ask.like.iter().map(one).collect()
}

struct Job<'a> {
    b: &'a Bench,
    w: &'a Watch,
    room: Room,
    seed: u32,
}

impl Job<'_> {
    // The thing without its ground, or `None` when that cannot be told.
    fn cut(&self, p: &Pixels, w: &Watch) -> Result<Option<Pixels>, String> {
        if p.open() {
            return Ok(Some(clean::cropped(p)).filter(clean::good));
        }
        w.say("Cutting it out", 0.0);
        let vision = Vision::new(&self.b.folder());
        let by_model = vision.and_then(|v| v.cut(&p.png(), &self.room.0, w).ok());
        // It may have ended because somebody stopped it.
        w.check()?;
        let good = by_model.filter(clean::good);
        let good = good.or_else(|| clean::cut(p).filter(clean::good));
        Ok(good.map(|p| clean::cropped(&p)))
    }

    // A picture as it came, and as it is after cleaning.
    fn paint(&self, e: &dyn Engine, ask: &Ask, w: &Watch) -> Result<[Pixels; 2], String> {
        let clear = ask.kind.alone() && e.clears();
        let like = likes(ask)?;
        let order = Order {
            text: &text::rules::whole(ask, clear),
            size: ask.size,
            seed: self.seed,
            like: &like,
            clear,
            tile: ask.kind == Kind::Texture,
            room: &self.room.0,
        };
        let png = e.make(&order, &w.within(0.0, 0.92))?;
        let whole = Pixels::read(&png).ok_or(BROKEN)?.small(LARGE);
        let w = w.within(0.92, 1.0);
        let done = match ask.kind {
            Kind::Object | Kind::Character => self.cut(&whole, &w)?,
            Kind::Texture => Some(clean::joined(&whole)),
            Kind::Scene | Kind::Photo => None,
        };
        let done = done.unwrap_or_else(|| whole.clone());
        Ok([whole, done])
    }

    fn picture(&self, e: &dyn Engine, ask: Ask) -> Result<Asset, String> {
        let [whole, done] = self.paint(e, &ask, self.w)?;
        let first = (ask.kind == Kind::Character).then(|| match ask.like.first() {
            Some(id) => shelf::first(id).unwrap_or_else(|| whole.png()),
            None => whole.png(),
        });
        self.kept(ask, e.name().into(), e.seeded(), &done, None, first)
    }

    fn model(
        &self,
        e: &dyn Engine,
        painter: Option<Box<dyn Engine>>,
        ask: Ask,
    ) -> Result<Asset, String> {
        let w = self.w.within(0.0, PICTURE_PART);
        let (from, by) = match (&painter, ask.like.first()) {
            (Some(p), _) => {
                let [_, done] = self.paint(p.as_ref(), &ask, &w)?;
                (
                    Some(done).filter(Pixels::open),
                    format!("{} and {}", p.name(), e.name()),
                )
            }
            (None, Some(id)) => (self.cut(&seen(id)?, &w)?, e.name().into()),
            (None, None) => (None, String::new()),
        };
        let from = from.ok_or("The thing cannot be told from what is behind it. A 3D model needs a picture of one thing on a plain ground.")?;
        let png = from.small(LIKE_SIDE).png();
        let order = Order {
            text: "",
            size: ask.size,
            seed: self.seed,
            like: std::slice::from_ref(&png),
            clear: true,
            tile: false,
            room: &self.room.0,
        };
        let glb = e.make(&order, &self.w.within(PICTURE_PART, 1.0))?;
        let seeded = e.seeded() && painter.is_none_or(|p| p.seeded());
        self.kept(ask, by, seeded, &from, Some(glb), Some(png))
    }

    fn kept(
        &self,
        mut ask: Ask,
        by: String,
        seeded: bool,
        picture: &Pixels,
        glb: Option<Vec<u8>>,
        first: Option<Vec<u8>>,
    ) -> Result<Asset, String> {
        self.w.check()?;
        ask.seed = seeded.then_some(self.seed);
        let new = New {
            name: ask.name(),
            made: Made { ask, by },
            bytes: &glb.unwrap_or_else(|| picture.png()),
            size: [picture.w, picture.h],
            small: picture.small(SMALL).png(),
            first,
        };
        made(&self.b.shelf, new)
    }
}

pub(super) fn any_seed() -> u32 {
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    shelf::add::number(&now.as_nanos().to_le_bytes()) & 0x7fff_ffff
}

// Makes what is asked for and puts it on the shelf. It takes from seconds to many minutes.
pub fn make(b: &Bench, secrets: &dyn SecretPort, ask: Ask, w: &Watch) -> Result<Asset, String> {
    let ask = ask.checked()?;
    let solid = ask.what == What::Model;
    let engine = pick(b, secrets, ask.what)?;
    let paints = solid && ask.like.is_empty();
    let painter = paints
        .then(|| pick(b, secrets, What::Picture))
        .transpose()?;
    let _own = alone(b)?;
    let _beside = w.beside(b.takes.clone());
    w.check()?;
    let job = Job {
        b,
        w,
        room: Room::new()?,
        seed: ask.seed.unwrap_or_else(any_seed),
    };
    match solid {
        true => job.model(engine.as_ref(), painter, ask),
        false => job.picture(engine.as_ref(), ask),
    }
}

// Whether something can be made as it is set up now, and if not, why.
pub fn ready(b: &Bench, secrets: &dyn SecretPort, what: What) -> Result<(), String> {
    pick(b, secrets, what).map(|_| ())
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
