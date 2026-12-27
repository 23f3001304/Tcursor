use crate::ai::director::ops::kinds::{may, Field, Kind};

const LIGHT: &str = "How bright: 1 as recorded, 0.6 dimmed.";

pub const GROUND: &[Field] = &[
    may("tone", Kind::Tone, "One flat colour."),
    may("from", Kind::Tone, "A gradient, with `to`."),
    may("mid", Kind::Tone, ""),
    may("to", Kind::Tone, ""),
    may("turn", Kind::Num(0.0, 360.0), "The gradient's direction."),
    may(
        "paper",
        Kind::Words(40),
        "A wallpaper of list_looks \"style\".",
    ),
    may("soft", Kind::Num(0.0, 1.0), "How blurred."),
    may("dark", Kind::Num(0.0, 0.8), "How much darker."),
];
pub const WINDOW: &[Field] = &[
    may(
        "room",
        Kind::Num(0.0, 0.25),
        "Ground on each side, in picture widths. 0 fills the picture.",
    ),
    may("corner", Kind::Num(0.0, 0.08), "0.016 is usual."),
    may("light", Kind::Num(0.0, 2.0), LIGHT),
];
pub const POINTER: &[Field] = &[
    may("show", Kind::Flag, ""),
    may(
        "set",
        Kind::Words(60),
        "A pointer set of list_looks \"style\".",
    ),
    may("size", Kind::Num(0.4, 3.0), "1.6 is usual."),
    may(
        "bounce",
        Kind::Num(0.0, 1.0),
        "How much it gives on a click.",
    ),
];
pub const CLICKS: &[Field] = &[
    may(
        "kind",
        Kind::Pick(&[
            "none",
            "ripple",
            "pulse",
            "glow",
            "shockwave",
            "particles",
            "neon",
        ]),
        "",
    ),
    may("tone", Kind::Tone, ""),
    may("much", Kind::Num(0.2, 1.0), ""),
];
pub const SUBTITLES: &[Field] = &[
    may("show", Kind::Flag, ""),
    may("place", Kind::Pick(&["bottom", "top"]), ""),
    may("size", Kind::Pick(&["s", "m", "l"]), ""),
    may("tone", Kind::Tone, ""),
    may("mark", Kind::Tone, "The word being said."),
    may("plate", Kind::Flag, "A plate behind them."),
    may("plate_tone", Kind::Tone, ""),
    may(
        "motion",
        Kind::Pick(&["none", "fade", "rise", "pop", "words"]),
        "",
    ),
];
pub const COLOURS: &[Field] = &[
    may(
        "kind",
        Kind::Pick(&[
            "none",
            "cinematic",
            "noir",
            "vintage",
            "frost",
            "golden",
            "midnight",
            "vivid",
            "dreamy",
        ]),
        "",
    ),
    may("light", Kind::Num(-1.0, 1.0), ""),
    may("contrast", Kind::Num(0.5, 1.5), "1 is as recorded."),
    may("edges", Kind::Num(0.0, 1.0), "Darker towards the edges."),
];
pub const WEBCAM: &[Field] = &[
    may("shape", Kind::Pick(&["circle", "rounded", "rect"]), ""),
    may("size", Kind::Num(0.1, 0.45), "In picture heights."),
    may(
        "corner",
        Kind::Pick(&["bottom_left", "bottom_right", "top_left", "top_right"]),
        "",
    ),
    may("light", Kind::Num(0.0, 2.0), LIGHT),
];
