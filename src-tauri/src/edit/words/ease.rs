use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    // The other names are what people who know other programs write.
    #[default]
    #[serde(
        alias = "in_out",
        alias = "ease_in_out",
        alias = "ease",
        alias = "soft"
    )]
    Smooth,
    #[serde(alias = "linear")]
    Even,
    #[serde(alias = "ease_in")]
    In,
    #[serde(alias = "ease_out")]
    Out,
    Snap,
    #[serde(alias = "back")]
    Over,
    Spring,
    Bounce,
    Ticks,
}
