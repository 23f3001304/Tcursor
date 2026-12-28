use super::kinds::{may, must, Kind, OpSpec};
use super::table::{FROM, LAYER, TO};
use crate::edit::ops::textops::{MAX_TEXT_CHARS, TEXT_STYLES};

const PLACES: [&str; 9] = [
    "top_left",
    "top_center",
    "top_right",
    "mid_left",
    "mid_center",
    "mid_right",
    "bottom_left",
    "bottom_center",
    "bottom_right",
];

// What a text of an older video can be changed by. New ones are made with `text`.
pub static OLD_TEXT: OpSpec = OpSpec {
    name: "text",
    say: "",
    fields: &[
        FROM,
        TO,
        must("text", Kind::Words(MAX_TEXT_CHARS), ""),
        may(
            "kind",
            Kind::Pick(&["title", "lower_third", "stat", "callout"]),
            "",
        ),
        may("sub", Kind::Words(MAX_TEXT_CHARS), ""),
        may("place", Kind::Pick(&PLACES), ""),
        may("shift", Kind::Shift, ""),
        may("size", Kind::Pick(&["xs", "s", "m", "l", "xl"]), ""),
        may("style", Kind::Pick(&TEXT_STYLES), ""),
        may(
            "enter",
            Kind::Pick(&["fade", "slide", "pop", "typewriter"]),
            "",
        ),
        may(
            "leave",
            Kind::Pick(&["fade", "slide", "pop", "typewriter"]),
            "",
        ),
        LAYER,
    ],
};
