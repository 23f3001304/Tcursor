use super::run::run;
use super::{Engine, Order};
use crate::card::{self, Need, Way};
use crate::make::packs;
use crate::make::watch::Watch;
use crate::packs::program;
use std::path::{Path, PathBuf};
use std::process::Command;

// Measured in MiB. It puts one of its models after the other onto the card, so the largest one counts.
const NEED: Need = Need {
    least: 1700,
    most: 1700,
};

// TRELLIS.2 through the program of trellis.cpp: a picture becomes a model with its surface.
pub struct Trellis {
    program: PathBuf,
    weights: PathBuf,
}

impl Trellis {
    pub fn new(folder: &Path) -> Option<Box<dyn Engine>> {
        let program = program(folder, packs::TRELLIS, "trellis-cli")?;
        let weights = folder.join(packs::SOLID);
        Some(Box::new(Self { program, weights }))
    }
}

// "[4/7] shape SLAT flow (512)" as the fourth of seven.
pub(super) fn stage(line: &str) -> Option<(u32, u32)> {
    let (n, of) = line
        .trim()
        .strip_prefix('[')?
        .split_once(']')?
        .0
        .split_once('/')?;
    let (n, of) = (n.parse().ok()?, of.parse().ok()?);
    (n > 0 && n <= of).then_some((n, of))
}

impl Engine for Trellis {
    fn name(&self) -> &'static str {
        "TRELLIS.2"
    }

    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let (from, out) = (o.room.join("from.png"), o.room.join("out.glb"));
        let first = o.like.first().ok_or("A 3D model needs a picture.")?;
        std::fs::write(&from, first).map_err(|e| e.to_string())?;
        let mut c = Command::new(&self.program);
        c.arg("--image").arg(&from).arg("--output").arg(&out);
        c.arg("--models").arg(&self.weights);
        // Without the graphics card it would take hours.
        c.args([
            "--res",
            "512",
            "--seed",
            &o.seed.to_string(),
            "--require-gpu",
            "--box-uv",
        ]);
        if let Way::Full(c) = card::way(NEED) {
            return Err(card::full(&c, "a 3D model", NEED.least));
        }
        w.say("Looking at the picture", 0.0);
        run(c, w, &mut |line| {
            if let Some((n, of)) = stage(line) {
                let what = match n {
                    1 | 2 => "Looking at the picture",
                    3..=5 => "Making the shape",
                    6 => "Making the surface",
                    _ => "Putting it together",
                };
                w.say(what, (n - 1) as f32 / of as f32);
            }
        })?;
        std::fs::read(out).map_err(|_| "The program ended without a model.".into())
    }
}
