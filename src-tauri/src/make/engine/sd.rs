use super::run::{run, NO_MEMORY};
use super::{Engine, Order};
use crate::make::fetch;
use crate::make::watch::Watch;
use std::path::{Path, PathBuf};
use std::process::Command;

// This model is made to need no more.
const STEPS: u32 = 4;
// The parts of the way: reading the weights, painting, and turning it into pixels.
const PAINT: [f32; 2] = [0.25, 0.9];

// FLUX.2 klein through the program of stable-diffusion.cpp. It puts weights that do not fit onto the card
// into the memory of the computer by itself.
pub struct Sd {
    program: PathBuf,
    folder: PathBuf,
}

impl Sd {
    pub fn new(folder: &Path) -> Option<Box<dyn Engine>> {
        let program = fetch::program(folder, fetch::SD, "sd-cli")?;
        let folder = folder.to_path_buf();
        Some(Box::new(Self { program, folder }))
    }

    fn command(&self, o: &Order, out: &Path, small: bool) -> std::io::Result<Command> {
        let words = o.room.join("words.txt");
        std::fs::write(&words, o.text)?;
        let mut c = Command::new(&self.program);
        c.arg("--diffusion-model")
            .arg(self.folder.join(fetch::KLEIN));
        c.arg("--vae").arg(self.folder.join(fetch::VAE));
        c.arg("--llm").arg(self.folder.join(fetch::WORDS));
        c.arg("--prompt-file").arg(&words);
        c.args(["-W", &o.size[0].to_string(), "-H", &o.size[1].to_string()]);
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
        if small {
            c.args(["--offload-to-cpu", "--vae-tiling"]);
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
        let once = |small: bool| {
            let c = self.command(o, &out, small).map_err(|e| e.to_string())?;
            let mut painted = false;
            w.say("Getting ready", 0.0);
            run(c, w, &mut |line| heard(line, &mut painted, w))
        };
        // Only the picture itself in the memory of the card, and in pieces: slower, but it fits.
        once(false).or_else(|e| if e == NO_MEMORY { once(true) } else { Err(e) })?;
        std::fs::read(out).map_err(|_| "The program ended without a picture.".into())
    }
}
