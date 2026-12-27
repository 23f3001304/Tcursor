use serde::{Deserialize, Serialize};

const BRIGHTEST: f32 = 2.0;

// How bright the recorded window and the webcam are: 1 as they were recorded, 0 black, 2 twice as bright.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct LightSettings {
    pub window: f32,
    pub camera: f32,
}

impl Default for LightSettings {
    fn default() -> Self {
        LightSettings {
            window: 1.0,
            camera: 1.0,
        }
    }
}

impl LightSettings {
    pub fn both(&self) -> [f32; 2] {
        [self.window, self.camera].map(|v| match v.is_finite() {
            true => v.clamp(0.0, BRIGHTEST),
            false => 1.0,
        })
    }
}
