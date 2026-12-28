use super::run::run;
use crate::card::{self, Need, Way};
use crate::make::clean::Pixels;
use crate::make::packs;
use crate::make::watch::Watch;
use crate::packs::program;
use std::path::{Path, PathBuf};
use std::process::Command;

// Measured with this model, in MiB.
const NEED: Need = Need {
    least: 1600,
    most: 1600,
};

// BiRefNet through the program of vision.cpp: finds the thing in a picture, whatever is behind it.
pub struct Vision {
    program: PathBuf,
    weights: PathBuf,
}

impl Vision {
    pub fn new(folder: &Path) -> Option<Self> {
        let weights = folder.join(packs::BIREFNET);
        let program = program(folder, packs::VISION, "vision-cli")?;
        weights.is_file().then_some(Self { program, weights })
    }

    pub fn cut(&self, png: &[u8], room: &Path, w: &Watch) -> Result<Pixels, String> {
        let [from, mask, out] = ["whole.png", "mask.png", "alone.png"].map(|n| room.join(n));
        std::fs::write(&from, png).map_err(|e| e.to_string())?;
        let mut c = Command::new(&self.program);
        c.arg("birefnet").arg("-m").arg(&self.weights);
        c.arg("-i").arg(&from).arg("-o").arg(&mask);
        c.arg("--composite").arg(&out);
        // Slower on the processor, but the cut is the same.
        if let Way::Full(_) = card::way(NEED) {
            c.args(["-b", "cpu"]);
        }
        run(c, w, &mut |_| {})?;
        let bytes = std::fs::read(out).map_err(|e| e.to_string())?;
        Pixels::read(&bytes).ok_or("It could not be cut out.".into())
    }
}
