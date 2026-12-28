use super::super::super::num::{Num, FAR};
use super::super::super::usual;
use super::{none, Bound};
use crate::edit::words::motion::Ease;
use serde::{Deserialize, Serialize};

const MAX_VIEWS: usize = 24;

// Where a stage is looked at from. `turn` goes around it, `tip` over it; x, y, z is the point that it looks at,
// in the units of the stage, and `near` how strong the perspective is, 0 to 1. `on` is the id of something that it
// looks at instead.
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
    #[serde(skip_serializing_if = "usual")]
    pub on: String,
    // How soft everything is that is nearer or further than what is sharp, 0 to 1. That is what the eye looks at
    // or the part with the id `sharp`, and `far` units behind it.
    #[serde(skip_serializing_if = "none")]
    pub focus: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub sharp: String,
    #[serde(skip_serializing_if = "none")]
    pub far: Option<Num>,
    // Where it goes from one time to the next, and how much it moves in between, 0 to 1.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<Look>,
    #[serde(skip_serializing_if = "none")]
    pub drift: Option<Num>,
}

impl Eye {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        let mut all: Vec<Bound> = vec![
            ("eye.turn", &mut self.turn, -FAR, FAR),
            ("eye.tip", &mut self.tip, -FAR, FAR),
            ("eye.roll", &mut self.roll, -FAR, FAR),
            ("eye.zoom", &mut self.zoom, 0.05, 50.0),
            ("eye.near", &mut self.near, 0.0, 1.0),
            ("eye.x", &mut self.x, -FAR, FAR),
            ("eye.y", &mut self.y, -FAR, FAR),
            ("eye.z", &mut self.z, -FAR, FAR),
            ("eye.focus", &mut self.focus, 0.0, 1.0),
            ("eye.far", &mut self.far, -FAR, FAR),
            ("eye.drift", &mut self.drift, 0.0, 1.0),
        ];
        all.extend(self.views.iter_mut().flat_map(Look::numbers));
        all
    }

    // Puts the views in their order, with times that can be.
    pub fn tidy(&mut self) {
        self.views.truncate(MAX_VIEWS);
        self.views
            .retain(|v| v.at.is_finite() && v.secs.is_finite());
        for v in &mut self.views {
            v.at = v.at.clamp(0.0, FAR);
            v.secs = v.secs.clamp(0.0, 600.0);
        }
        self.views.sort_by(|a, b| a.at.total_cmp(&b.at));
    }
}

// One place that the eye goes to. At `at` it sets off, and `secs` later it is there. What is missing stays as it
// was before.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Look {
    pub at: f32,
    pub secs: f32,
    #[serde(skip_serializing_if = "usual")]
    pub ease: Ease,
    #[serde(skip_serializing_if = "usual")]
    pub on: String,
    // How much of the stage it fills with what it looks at, 0 to 1.
    #[serde(skip_serializing_if = "none")]
    pub size: Option<Num>,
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

impl Default for Look {
    fn default() -> Self {
        Look {
            at: 0.0,
            secs: 1.4,
            ease: Ease::default(),
            on: String::new(),
            size: None,
            turn: None,
            tip: None,
            roll: None,
            zoom: None,
            near: None,
            x: None,
            y: None,
            z: None,
        }
    }
}

impl Look {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("eye.views.size", &mut self.size, 0.02, 4.0),
            ("eye.views.turn", &mut self.turn, -FAR, FAR),
            ("eye.views.tip", &mut self.tip, -FAR, FAR),
            ("eye.views.roll", &mut self.roll, -FAR, FAR),
            ("eye.views.zoom", &mut self.zoom, 0.05, 50.0),
            ("eye.views.near", &mut self.near, 0.0, 1.0),
            ("eye.views.x", &mut self.x, -FAR, FAR),
            ("eye.views.y", &mut self.y, -FAR, FAR),
            ("eye.views.z", &mut self.z, -FAR, FAR),
        ]
    }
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

impl Lamp {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("lamp.turn", &mut self.turn, -FAR, FAR),
            ("lamp.up", &mut self.up, -90.0, 90.0),
            ("lamp.strength", &mut self.strength, 0.0, 4.0),
            ("lamp.warm", &mut self.warm, -1.0, 1.0),
            ("lamp.soft", &mut self.soft, 0.0, 1.0),
            ("lamp.rim", &mut self.rim, 0.0, 3.0),
            ("lamp.shade", &mut self.shade, 0.0, 1.0),
        ]
    }
}

// The floor on which shadows fall: `y` in the units of the stage, without it under the lowest thing. With a `fill` the
// things stand in a studio: a floor of this colour that goes over into the wall, under a large lamp that is close.
// `mirror` is how clearly they are seen in it, 0 to 1.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Floor {
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub alpha: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub fill: String,
    #[serde(skip_serializing_if = "none")]
    pub mirror: Option<Num>,
}

impl Floor {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("floor.y", &mut self.y, -FAR, FAR),
            ("floor.alpha", &mut self.alpha, 0.0, 1.0),
            ("floor.mirror", &mut self.mirror, 0.0, 1.0),
        ]
    }
}
