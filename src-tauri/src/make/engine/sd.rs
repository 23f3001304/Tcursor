use super::run::{run, NO_MEMORY};
use super::{Engine, Order};
use crate::card::{self, Need, Way};
use crate::make::packs;
use crate::make::watch::Watch;
use crate::packs::program;
use std::path::{Path, PathBuf};
use std::process::Command;

// This model is made to need no more.
const STEPS: u32 = 4;
// The parts of the way: reading the weights, painting, and turning it into pixels.
const PAINT: [f32; 2] = [0.25, 0.9];

// What the program itself takes besides what it may be told to keep to, in MiB.
const BESIDE: u32 = 550;
// Measured with this model: so much for the smallest picture, and so much more for each million pixels.
const LEAST: f32 = 1450.0;
const PER_MILLION: f32 = 660.0;
const PER_LIKE: f32 = 250.0;
// More does not make it faster.
const MOST: f32 = 2.2;
const SIDE: u32 = 16;

fn need([w, h]: [u32; 2], likes: usize) -> Need {
    let millions = w as f32 * h as f32 / 1e6;
    let own = LEAST + PER_MILLION * millions + PER_LIKE * likes as f32;
    Need {
        least: own as u32 + BESIDE,
        most: (own * MOST) as u32 + BESIDE,
    }
}

// Smaller and smaller, but not below half a million pixels, where a picture is no use in a film.
fn smaller([w, h]: [u32; 2]) -> Option<[u32; 2]> {
    let less = |v: u32| (v as f32 * 0.85) as u32 / SIDE * SIDE;
    let next = [less(w), less(h)];
    (next[0] * next[1] >= 500_000).then_some(next)
}

// FLUX.2 klein through the program of stable-diffusion.cpp. It puts weights that do not fit onto the card
// into the memory of the computer by itself.
pub struct Sd {
    program: PathBuf,
    folder: PathBuf,
}

impl Sd {
    pub fn new(folder: &Path) -> Option<Box<dyn Engine>> {
        let program = program(folder, packs::SD, "sd-cli")?;
        let folder = folder.to_path_buf();
        Some(Box::new(Self { program, folder }))
    }

    // `most` is how much of the card it may take in MiB. INVARIANT: it is always told, because the program fills
    // the card otherwise, and with it everything else on the screen begins to stumble.
    fn command(
        &self,
        o: &Order,
        [w, h]: [u32; 2],
        out: &Path,
        most: Option<u32>,
    ) -> std::io::Result<Command> {
        let words = o.room.join("words.txt");
        std::fs::write(&words, o.text)?;
        let mut c = Command::new(&self.program);
        c.arg("--diffusion-model")
            .arg(self.folder.join(packs::KLEIN));
        c.arg("--vae").arg(self.folder.join(packs::VAE));
        c.arg("--llm").arg(self.folder.join(packs::WORDS));
        c.arg("--prompt-file").arg(&words);
        c.args(["-W", &w.to_string(), "-H", &h.to_string()]);
        c.args(["--steps", &STEPS.to_string(), "--cfg-scale", "1.0"]);
        c.args(["--sampling-method", "euler", "-s", &o.seed.to_string()]);
        for (i, png) in o.like.iter().enumerate() {
            let file = o.room.join(format!("like-{i}.png"));
            std::fs::write(&file, png)?;
            c.arg("-r").arg(file);
        }
        if o.tile {
            c.arg("--circular");
        }
        if let Some(most) = most {
            let own = most.saturating_sub(BESIDE) as f32 / 1024.0;
            c.args(["--max-vram", &format!("{own:.2}"), "--vae-tiling"]);
        }
        c.arg("--disable-image-metadata").arg("-o").arg(out);
        Ok(c)
    }
}

// "  |=====>    | 2/4 - 1.31s/it" as 2 of 4. Weights are counted the same way, with # for =.
pub(super) fn counted(line: &str) -> Option<(u32, u32)> {
    let (_, after) = line.split_once('|')?.1.split_once('|')?;
    let (n, of) = after.trim().split(' ').next()?.split_once('/')?;
    let (n, of) = (n.parse().ok()?, of.parse().ok()?);
    (of > 0 && n <= of).then_some((n, of))
}

pub(super) fn heard(line: &str, painted: &mut bool, w: &Watch) {
    let Some((n, of)) = counted(line) else {
        return;
    };
    let part = n as f32 / of as f32;
    let [from, to] = PAINT;
    if of == STEPS && !line.contains('#') {
        w.say("Painting", from + (to - from) * part);
        *painted |= n == of;
    } else if *painted {
        w.say("Finishing the picture", to + (1.0 - to) * part);
    } else {
        w.say("Getting ready", from * part);
    }
}

impl Engine for Sd {
    fn name(&self) -> &'static str {
        "FLUX.2 klein 4B"
    }

    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let out = o.room.join("out.png");
        let once = |size: [u32; 2], most: Option<u32>| {
            let c = self.command(o, size, &out, most);
            let c = c.map_err(|e| e.to_string())?;
            let mut painted = false;
            w.say("Getting ready", 0.0);
            run(c, w, &mut |line| heard(line, &mut painted, w))
        };
        let mut size = o.size;
        let mut of = need(size, o.like.len());
        let mut way = card::way(of);
        loop {
            let made = match way {
                Way::Card(most) => once(size, Some(most)),
                Way::Unknown => once(size, Some(of.least)),
                Way::Full(_) => Err(NO_MEMORY.to_string()),
            };
            match (made, smaller(size)) {
                (Err(e), Some(less)) if e == NO_MEMORY => {
                    size = less;
                    of = need(size, o.like.len());
                    way = card::at_once(of);
                }
                (Err(e), None) if e == NO_MEMORY => {
                    let c = card::Card::now();
                    return Err(c.map_or(e, |c| card::full(&c, "a picture", of.least)));
                }
                (Err(e), _) => return Err(e),
                (Ok(()), _) => break,
            }
        }
        std::fs::read(out).map_err(|_| "The program ended without a picture.".into())
    }
}
