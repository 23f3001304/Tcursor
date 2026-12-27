use super::made::all_of_it;
use super::words::patch::{lay, unknown};
use super::words::FREE_TEXT;
use crate::export::looks::catalog::{entry, Place};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const FAR: f32 = 1.5;
const SIZES: (f32, f32) = (0.1, 4.0);
const BRIGHTEST: f32 = 2.0;

fn none(v: &f32) -> bool {
    *v == 0.0
}

fn stays(v: &[f32; 2]) -> bool {
    *v == [0.0; 2]
}

// How the words of a ready-made look are moved from where they usually are. `at` is in parts of the picture,
// `turn` in degrees, `light` 1 as usual. `dark` and `soft` say what the picture behind them does; without them it
// does what the look wants.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Stand {
    #[serde(skip_serializing_if = "stays")]
    pub at: [f32; 2],
    #[serde(skip_serializing_if = "all_of_it")]
    pub size: f32,
    #[serde(skip_serializing_if = "none")]
    pub turn: f32,
    #[serde(skip_serializing_if = "all_of_it")]
    pub alpha: f32,
    #[serde(skip_serializing_if = "all_of_it")]
    pub light: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft: Option<f32>,
}

impl Default for Stand {
    fn default() -> Self {
        Stand {
            at: [0.0; 2],
            size: 1.0,
            turn: 0.0,
            alpha: 1.0,
            light: 1.0,
            dark: None,
            soft: None,
        }
    }
}

// A free text has all of this itself, and a look without words has nothing to move.
pub fn can_stand(look: &str) -> bool {
    look != FREE_TEXT && entry(look).is_some_and(|e| e.place == Place::Words)
}

impl Stand {
    pub fn is_usual(&self) -> bool {
        *self == Stand::default()
    }

    fn tidy(mut self) -> Stand {
        let within = |v: f32, lo: f32, hi: f32, or: f32| match v.is_finite() {
            true => v.clamp(lo, hi),
            false => or,
        };
        self.at = self.at.map(|v| within(v, -FAR, FAR, 0.0));
        self.size = within(self.size, SIZES.0, SIZES.1, 1.0);
        self.turn = within(self.turn, -360.0, 360.0, 0.0);
        self.alpha = within(self.alpha, 0.0, 1.0, 1.0);
        self.light = within(self.light, 0.0, BRIGHTEST, 1.0);
        self.dark = self.dark.map(|v| within(v, 0.0, 1.0, 0.0));
        self.soft = self.soft.map(|v| within(v, 0.0, 1.0, 0.0));
        self
    }
}

// Lays a change over it: a key that is `null` goes back to its usual value.
pub fn stood(now: &Stand, with: &Value) -> Result<Stand, String> {
    if !with.is_object() {
        return Err("it is an object, such as {\"alpha\": 0.6}".into());
    }
    let full = json!({
        "at": [0.1, 0.0], "size": 1.0, "turn": 0.0, "alpha": 1.0, "light": 1.0, "dark": 0.5, "soft": 0.5,
    });
    if let Some(why) = unknown(with, &full, "") {
        return Err(why);
    }
    let mut all = serde_json::to_value(now).map_err(|e| e.to_string())?;
    lay(&mut all, with);
    let next: Stand = serde_json::from_value(all).map_err(|e| e.to_string())?;
    Ok(next.tidy())
}

#[cfg(test)]
#[path = "stand_tests.rs"]
mod tests;
