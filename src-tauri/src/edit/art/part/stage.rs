use super::super::num::{Num, FAR};
use super::super::usual;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn none<T>(v: &Option<T>) -> bool {
    v.is_none()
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

// Where a stage is looked at from. `turn` goes around it, `tip` over it; x, y, z is the point that it looks at,
// in the units of the stage, and `near` how strong the perspective is, 0 to 1.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Eye {
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub tip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub roll: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub zoom: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub near: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
}

// The light on a stage: where it comes from in degrees, how strong, warm and soft it is, how bright edges are
// and how dark shadows.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Lamp {
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub up: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub strength: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub warm: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub soft: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub rim: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub shade: Option<Num>,
}

// The floor on which shadows fall: `y` in the units of the stage, without it under the lowest thing.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Floor {
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub alpha: Option<Num>,
}

// How a part of a model is moved out of its place, around its own middle.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Joint {
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub tip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub flip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub scale: Option<Num>,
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
}

pub type Bound<'a> = (&'static str, &'a mut Option<Num>, f32, f32);

impl Solid {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        let mut all = vec![
            ("z", &mut self.z, -FAR, FAR),
            ("deep", &mut self.deep, 0.0, FAR),
        ];
        if let Some(e) = &mut self.eye {
            all.extend([
                ("eye.turn", &mut e.turn, -FAR, FAR),
                ("eye.tip", &mut e.tip, -FAR, FAR),
                ("eye.roll", &mut e.roll, -FAR, FAR),
                ("eye.zoom", &mut e.zoom, 0.05, 50.0),
                ("eye.near", &mut e.near, 0.0, 1.0),
                ("eye.x", &mut e.x, -FAR, FAR),
                ("eye.y", &mut e.y, -FAR, FAR),
                ("eye.z", &mut e.z, -FAR, FAR),
            ]);
        }
        if let Some(l) = &mut self.lamp {
            all.extend([
                ("lamp.turn", &mut l.turn, -FAR, FAR),
                ("lamp.up", &mut l.up, -90.0, 90.0),
                ("lamp.strength", &mut l.strength, 0.0, 4.0),
                ("lamp.warm", &mut l.warm, -1.0, 1.0),
                ("lamp.soft", &mut l.soft, 0.0, 1.0),
                ("lamp.rim", &mut l.rim, 0.0, 3.0),
                ("lamp.shade", &mut l.shade, 0.0, 1.0),
            ]);
        }
        if let Some(f) = &mut self.floor {
            all.extend([
                ("floor.y", &mut f.y, -FAR, FAR),
                ("floor.alpha", &mut f.alpha, 0.0, 1.0),
            ]);
        }
        for j in self.joints.values_mut() {
            all.extend([
                ("joints.x", &mut j.x, -FAR, FAR),
                ("joints.y", &mut j.y, -FAR, FAR),
                ("joints.z", &mut j.z, -FAR, FAR),
                ("joints.turn", &mut j.turn, -FAR, FAR),
                ("joints.tip", &mut j.tip, -FAR, FAR),
                ("joints.flip", &mut j.flip, -FAR, FAR),
                ("joints.scale", &mut j.scale, 0.0, 100.0),
            ]);
        }
        all
    }
}
