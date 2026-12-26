use crate::ai::llm::node::{one_of, typed, Node};

pub const LAYOUTS: [&str; 3] = ["presenter", "camera", "camera_only"];
pub const STYLES: [&str; 3] = ["title", "lower_third", "callout"];
pub const SIZES: [&str; 5] = ["xs", "s", "m", "l", "xl"];
pub const PLACES: [&str; 9] = [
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    From,
    To,
    Rect,
    Scale,
    Glide,
    Layout,
    Factor,
    Style,
    Words,
    Sub,
    Place,
    Size,
    Strength,
}
use Field::*;

impl Field {
    pub fn name(self) -> &'static str {
        match self {
            From => "from",
            To => "to",
            Rect => "rect",
            Scale => "scale",
            Glide => "glide",
            Layout => "layout",
            Factor => "factor",
            Style => "style",
            Words => "words",
            Sub => "sub",
            Place => "place",
            Size => "size",
            Strength => "strength",
        }
    }

    pub fn schema(self) -> Node {
        match self {
            From | To | Scale | Glide | Factor | Strength => typed("number"),
            Words | Sub => typed("string"),
            Layout => one_of(&LAYOUTS),
            Style => one_of(&STYLES),
            Place => one_of(&PLACES),
            Size => one_of(&SIZES),
            Rect => Node::Obj(vec![
                ("type", "array".into()),
                ("items", typed("number")),
                ("minItems", Node::Num(4)),
                ("maxItems", Node::Num(4)),
            ]),
        }
    }

    pub fn hint(self) -> String {
        match self {
            From => "seconds, where it starts".into(),
            To => "seconds, where it ends".into(),
            Rect => "[x,y,w,h], the box around the thing, as parts of the frame from 0 to 1".into(),
            Scale => "how close, 1.2 to 4".into(),
            Glide => {
                "seconds the camera takes to move in; larger is slower, smaller is quicker".into()
            }
            Layout => LAYOUTS.join(" or "),
            Factor => "2 is twice as fast, 0.5 is half as fast".into(),
            Style => {
                "title (large, in the middle) or lower_third (a name and a role) or callout (a small remark)"
                    .into()
            }
            Words => "the exact words to show".into(),
            Sub => "a second, smaller line".into(),
            Place => PLACES.join(" or "),
            Size => format!("{}, smallest to largest", SIZES.join(" ")),
            Strength => "0 to 100".into(),
        }
    }
}
