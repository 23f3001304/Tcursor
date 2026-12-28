mod eye;
mod own;

use super::super::num::{Num, FAR};
use super::super::usual;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub use eye::{Eye, Floor, Lamp, Look};
pub use own::{Apart, Axis, Cut, Joint, Pin, Stream};

fn none<T>(v: &Option<T>) -> bool {
    v.is_none()
}

// A part by its id, and which of its copies: "bar:3" is the third one of "bar".
pub fn copy(name: &str) -> (&str, Option<usize>) {
    let nth = |n: &str| Some(n.parse::<usize>().ok()?.max(1) - 1);
    match name.rsplit_once(':') {
        Some((id, n)) if nth(n).is_some() => (id, nth(n)),
        _ => (name, None),
    }
}

// What a thing in a stage is made of.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stuff {
    Matte,
    Glossy,
    Metal,
    Glass,
    Glow,
    Clay,
    // Glass over light: what lies on it is as bright as on a device.
    Screen,
    Paper,
    Rubber,
    // Smooth, with a wide soft gleam.
    Satin,
    // A colour under clear varnish.
    Lacquer,
    Stone,
    // Metal with fine lines from the left to the right.
    Brushed,
}

// The bodies that no flat part stands for. They stand upright in their box.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    #[default]
    Cube,
    Ball,
    Capsule,
    Tube,
    Cone,
    Ring,
    // `points` turned around the upright axis: how far out, how high.
    Turned,
}

// What only counts in a stage. All of it lies in the part itself when it is written.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Solid {
    // The middle of the part towards the viewer, and how thick it is.
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub deep: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub stuff: Option<Stuff>,
    #[serde(skip_serializing_if = "usual")]
    pub shape: Body,
    #[serde(skip_serializing_if = "none")]
    pub eye: Option<Eye>,
    #[serde(skip_serializing_if = "none")]
    pub lamp: Option<Lamp>,
    #[serde(skip_serializing_if = "none")]
    pub floor: Option<Floor>,
    // Which movement of a model is played, and what else its parts do.
    #[serde(skip_serializing_if = "usual")]
    pub act: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub joints: BTreeMap<String, Joint>,
    // What is taken away so that one sees inside, and how thick the wall of a body is that is hollow there.
    #[serde(skip_serializing_if = "none")]
    pub cut: Option<Cut>,
    #[serde(skip_serializing_if = "none")]
    pub shell: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub apart: Option<Apart>,
    // It lies flat on the sheet, but holds on to a spot in a stage.
    #[serde(skip_serializing_if = "none")]
    pub pin: Option<Pin>,
    // Its copies ride along `along` without end.
    #[serde(skip_serializing_if = "none")]
    pub stream: Option<Stream>,
    // How far a picture is bent around its upright axis, in degrees.
    #[serde(skip_serializing_if = "none")]
    pub curl: Option<Num>,
    // How much of a frame a stage is open for, 0 to 1: what is fast becomes soft.
    #[serde(skip_serializing_if = "none")]
    pub shutter: Option<Num>,
}

pub type Bound<'a> = (&'static str, &'a mut Option<Num>, f32, f32);

impl Solid {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        let mut all = vec![
            ("z", &mut self.z, -FAR, FAR),
            ("deep", &mut self.deep, 0.0, FAR),
            ("shell", &mut self.shell, 0.0, FAR),
            ("curl", &mut self.curl, -340.0, 340.0),
            ("shutter", &mut self.shutter, 0.0, 1.0),
        ];
        all.extend(self.eye.iter_mut().flat_map(Eye::numbers));
        all.extend(self.lamp.iter_mut().flat_map(Lamp::numbers));
        all.extend(self.floor.iter_mut().flat_map(Floor::numbers));
        all.extend(self.joints.values_mut().flat_map(Joint::numbers));
        all.extend(self.cut.iter_mut().flat_map(Cut::numbers));
        all.extend(self.apart.iter_mut().flat_map(Apart::numbers));
        all.extend(self.pin.iter_mut().flat_map(Pin::numbers));
        all.extend(self.stream.iter_mut().flat_map(Stream::numbers));
        all
    }
}
