use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Glow,
    Liquid,
    Glitch,
    Split,
    Ripple,
    Rays,
    Glass,
    Dots,
    Pixels,
    Lines,
    Long,
    // The letters become an opening onto the picture as it is, without the blur and the dark behind them.
    Picture,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum When {
    #[default]
    Always,
    Coming,
    Leaving,
    Ends,
    // In short bursts, now and then.
    Bursts,
    // While one line or word gives way to the next one in its place.
    Turns,
}

// Something that happens to the finished letters as one picture.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Finish {
    pub look: Kind,
    pub much: f32,
    pub when: When,
}

impl Default for Finish {
    fn default() -> Self {
        Finish {
            look: Kind::Glow,
            much: 0.5,
            when: When::Always,
        }
    }
}
