use serde::{Deserialize, Serialize};

const NAME: usize = 40;
const MOST_POINTS: usize = 24;
const ROUNDEST: f32 = 540.0;
const WIDEST: f32 = 200.0;
const FARTHEST: f32 = 600.0;

// Which picture an object is in: the recorded screen or the webcam.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Of {
    #[default]
    Screen,
    Cam,
}

// A box is drawn by hand and needs no model. A thing is found by a point, a box or words, a person by itself.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Box,
    Thing,
    Person,
}

fn none(v: &f32) -> bool {
    *v == 0.0
}

// Something in the recording that has a name, so an effect can be for it alone. Its places are shares of its
// picture, its times are on the recording's own clock, and what is in pixels is so in a picture 1080 high.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Object {
    pub id: String,
    pub name: String,
    pub of: Of,
    pub kind: Kind,
    // The moment it was found at.
    pub at_ms: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rect: Option<[f32; 4]>,
    // Places that belong to it (1) and places that do not (0), as x, y and which of the two.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub say: Option<String>,
    #[serde(skip_serializing_if = "none")]
    pub round: f32,
    // When it is there.
    pub start_ms: u32,
    pub end_ms: u32,
}

impl Object {
    pub fn tidy(mut self, all_ms: u32) -> Object {
        let share = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.5
            }
        };
        self.name = self.name.trim().chars().take(NAME).collect();
        self.rect = self.rect.and_then(crate::edit::ops::effects::clamp_rect);
        self.points.truncate(MOST_POINTS);
        for p in &mut self.points {
            *p = [share(p[0]), share(p[1]), if p[2] > 0.5 { 1.0 } else { 0.0 }];
        }
        self.say = self.say.map(|s| s.trim().to_string());
        self.say = self.say.filter(|s| !s.is_empty());
        self.round = within(self.round, 0.0, ROUNDEST);
        self.end_ms = self.end_ms.min(all_ms);
        self.start_ms = self.start_ms.min(self.end_ms);
        self.at_ms = self.at_ms.min(all_ms);
        self
    }

    // Whether there is enough to look for it.
    pub fn told(&self) -> bool {
        match self.kind {
            Kind::Box => self.rect.is_some(),
            Kind::Person => true,
            Kind::Thing => {
                let some = self.points.iter().any(|p| p[2] > 0.5);
                some || self.rect.is_some() || self.say.is_some()
            }
        }
    }
}

fn within(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        lo.max(0.0)
    }
}

// An effect for one object, or for everything but it. `soft` is how wide the change from one to the other is,
// `grow` how far the shape reaches over its edge, or stays inside it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Only {
    pub object: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rest: bool,
    #[serde(skip_serializing_if = "none")]
    pub soft: f32,
    #[serde(skip_serializing_if = "none")]
    pub grow: f32,
    // With `rest`: how far from the object the effect goes. At 0 it goes everywhere.
    #[serde(skip_serializing_if = "none")]
    pub reach: f32,
}

impl Only {
    pub fn tidy(mut self) -> Only {
        self.soft = within(self.soft, 0.0, WIDEST);
        self.grow = within(self.grow, -WIDEST, WIDEST);
        self.reach = within(self.reach, 0.0, FARTHEST);
        self
    }
}

#[cfg(test)]
#[path = "object_tests.rs"]
mod tests;
