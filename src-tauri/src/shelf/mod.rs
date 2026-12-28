pub mod add;
mod brought;
pub mod commands;
mod image;
mod look;
mod roots;
mod solid;

pub use brought::bring;
pub use image::{coarse, image, shadow, smaller, Image, BEYOND, ROOM};
pub use look::{asset, begin, drawing, first, forget, missing, shown};
pub use roots::{also, home, near};
pub use solid::{model, Figure};

use crate::make::Made;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Picture,
    // Pictures that follow one another: a GIF or a short video.
    Moving,
    // Parts that can be changed one by one: an SVG, or a graphic that was kept.
    Drawing,
    // A 3D file: a character, a product or a scene.
    Model,
}

// Something the user keeps for graphics. INVARIANT: its id follows from what is in it, so one id means the same
// thing in every folder, and a film can carry its own copy.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    // In pixels, or in the units of a drawing.
    pub size: [f32; 2],
    pub frames: u32,
    pub fps: f32,
    // The names of what can be moved in it.
    pub parts: Vec<String>,
    // The names of the movements a model brings along.
    pub moves: Vec<String>,
    // The file it came from.
    pub from: String,
    pub added_ms: u64,
    // Of something that TCursor made: from which words, and with what.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made: Option<Made>,
}

pub(crate) const ABOUT: &str = "asset.json";
pub(crate) const PICTURE: &str = "picture.png";
pub(crate) const THUMB: &str = "thumb.png";
pub(crate) const FRAMES: &str = "frames";
// A frame of a moving picture: with see-through parts, or without them and much smaller.
pub(crate) const CLEAR: &str = "png";
pub(crate) const FULL: &str = "jpg";
pub(crate) const DRAWING: &str = "drawing.json";
pub(crate) const MODEL: &str = "model";
pub(crate) const LIKE: &str = "like";
pub(crate) const FIRST: &str = "first.png";

impl Asset {
    pub fn secs(&self) -> f32 {
        self.frames as f32 / self.fps.max(1.0)
    }
}

#[cfg(test)]
#[path = "shelf_tests.rs"]
mod tests;
