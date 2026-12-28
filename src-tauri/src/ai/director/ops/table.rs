use super::build::motion::FEELS;
use super::build::only;
use super::build::style;
use super::kinds::{may, must, Field, Kind, OpSpec};
use crate::edit::ops::looks::MAX_PARTS;
use crate::edit::ops::textops::{MAX_TEXT_CHARS, TEXT_STYLES};
use crate::edit::words::MAX_CHARS;

pub const CHANGE: &str = "change";

pub const LAYOUTS: [&str; 5] = [
    "screen",
    "camera",
    "presenter",
    "screen_only",
    "camera_only",
];
pub const MARKS: [&str; 4] = ["spotlight", "blur", "pixelate", "highlight"];
const ASPECTS: [&str; 5] = [
    "source",
    "wide_16x9",
    "vertical_9x16",
    "square_1x1",
    "classic_4x3",
];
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
pub const CLEARS: [&str; 10] = [
    "zooms", "cuts", "speeds", "layouts", "texts", "graphics", "captions", "looks", "marks",
    "camera",
];

const FROM: Field = must("from", Kind::At, "");
const TO: Field = must("to", Kind::At, "");
const LAYER: Field = may("layer", Kind::Count(20), "The row. A higher row wins.");
const ONLY: Field = may("only", Kind::Part(only::ONLY), "Not for everything, but for one object, as in {\"object\": \"o1\"}. Read how_to objects first.");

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

pub static OPS: [OpSpec; 22] = [
    OpSpec {
        name: "zoom",
        say: "Go closer to a thing, stay on it, and go back out before `to`. A zoom that starts where another one ends is reached directly, without going out in between.",
        fields: &[
            FROM,
            TO,
            may("on", Kind::Area, "The box of what the viewer should look at, from look_at_recording or look_at_screen. How close and where is worked out from it: all of it in the picture, with room around it, and nothing next to it cut in half. The answer says what is shown. This is the way to zoom."),
            may("tight", Kind::Flag, "Only with on: true goes closer than usual, for one line or one number that has to fill the picture."),
            may("follow", Kind::Flag, "true keeps the pointer in the picture instead, for dragging and drawing. Needs scale."),
            may("scale", Kind::Num(1.1, 5.0), "Only without on. 2 shows half the width."),
            may("at", Kind::Spot, "Only without on: the middle of the part to show."),
            may("feel", Kind::Pick(&FEELS), "calm (when left out): sets off gently and lands softly in 0.9 s. quick: 0.5 s, for a series of clicks. slow: drifts closer all the time it is there, for a title or a result that stands."),
            may("move_in", Kind::Num(0.1, 4.0), "Seconds to get there, inside the zoom's time, when feel does not suit."),
            may("move_out", Kind::Num(0.1, 4.0), "Seconds to get back, inside the zoom's time."),
            LAYER,
        ],
    },
    OpSpec {
        name: "cut",
        say: "Leave this stretch out of the finished video.",
        fields: &[FROM, TO],
    },
    OpSpec {
        name: "speed",
        say: "Play this stretch faster or slower. The sound goes with it.",
        fields: &[FROM, TO, must("times", Kind::Num(0.25, 8.0), "2 is twice as fast.")],
    },
    OpSpec {
        name: "trim",
        say: "Set where the video starts and ends. Everything outside is left out.",
        fields: &[FROM, TO],
    },
    OpSpec {
        name: "split",
        say: "Split the video into two clips here, so that they can be moved or dissolve into each other.",
        fields: &[must("at", Kind::At, "")],
    },
    OpSpec {
        name: "join",
        say: "Undo a split: this clip and the one after it are one again.",
        fields: &[must("id", Kind::Id, "The earlier of the two clips.")],
    },
    OpSpec {
        name: "move_clip",
        say: "Move a clip to another place in the order.",
        fields: &[must("id", Kind::Id, ""), must("place", Kind::Count(500), "0 is first.")],
    },
    OpSpec {
        name: "dissolve",
        say: "Let the clip before this one melt into it.",
        fields: &[
            must("id", Kind::Id, "The later of the two clips."),
            must("secs", Kind::Num(0.0, 2.0), "0 takes it away. 0.3 to 0.6 is usual."),
        ],
    },
    OpSpec {
        name: "layout",
        say: "How the screen and the webcam share the picture for a while. Only for recordings with a webcam.",
        fields: &[
            FROM,
            TO,
            must("layout", Kind::Pick(&LAYOUTS), "screen: the webcam in a corner. camera: side by side. presenter: the webcam large. screen_only and camera_only: just one of them."),
        ],
    },
    OpSpec {
        name: "text",
        say: "Words on the picture, with letters and a movement of your own. Read how_to text before the first one.",
        fields: &[
            FROM,
            TO,
            must("text", Kind::Words(MAX_CHARS), "A new line starts a new line, words in *stars* stand out, {0>128} counts up."),
            may("words", Kind::Settings, "How it looks, stands and moves, as in {\"style\": \"tight\", \"motion\": \"line-up\", \"spot\": {\"at\": [0.5, 0.2]}}. null puts a part back."),
            may("made", Kind::Settings, "An effect that works on the letters themselves, as in {\"like\": \"wet-ink\"}, or one of your own: how_to effects."),
            may("set", Kind::Settings, "The sliders of that effect."),
            ONLY,
            LAYER,
        ],
    },
    OpSpec {
        name: "effect",
        say: "An effect of your own, or a ready-made one with your changes. Read how_to effects before the first one.",
        fields: &[
            may("from", Kind::At, "Not needed with whole."),
            may("to", Kind::At, "Not needed with whole."),
            may("whole", Kind::Flag, "For the whole video. Not on a cut."),
            may("like", Kind::Words(40), "A ready-made one from list_looks, such as dive."),
            may("made", Kind::Settings, "The effect itself, or what is different from the ready-made one."),
            may("set", Kind::Settings, "Its sliders, such as {\"far\": 0.8}. null puts one back."),
            may("strength", Kind::Num(0.0, 1.0), "Only for effects whose formulas use `s`."),
            may("box", Kind::Area, "[x, y, width, height] of the part it is about, in parts of the recorded screen."),
            ONLY,
            LAYER,
        ],
    },
    OpSpec {
        name: "graphic",
        say: "A drawing of your own: a chart, a diagram, a big number, a name card, a character, anything made of parts that move. Read how_to graphics before the first one.",
        fields: &[
            FROM,
            TO,
            may("like", Kind::Words(40), "A ready-made one from list_looks graphics, or one the user keeps from list_assets, to begin with."),
            may("art", Kind::Settings, "The drawing, or what is different from the ready-made one, as in {\"say\": \"Hours saved\", \"data\": {\"rows\": [[\"Before\", 6], [\"Now\", 1]]}}. In `parts`, an object changes parts by their id."),
            ONLY,
            LAYER,
        ],
    },
    OpSpec {
        name: "caption",
        say: "A subtitle: what is being said. For anything else use text.",
        fields: &[FROM, TO, must("text", Kind::Words(300), "")],
    },
    OpSpec {
        name: "look",
        say: "One effect from list_looks. Read its group there first.",
        fields: &[
            must("look", Kind::Words(40), "The key, such as tilt."),
            may("from", Kind::At, "Not needed with whole."),
            may("to", Kind::At, "Not needed with whole."),
            may("whole", Kind::Flag, "For the whole video."),
            may("strength", Kind::Num(0.0, 1.0), "0.6 when left out. Lower is calmer."),
            may("set", Kind::Settings, "The effect's own settings, such as {\"side\": \"left\", \"shine\": 0.3}. null puts one back."),
            may("box", Kind::Area, "[x, y, width, height] of the part it is about, in parts of the recorded screen."),
            may("parts", Kind::Areas(MAX_PARTS), "Several such boxes, for effects that need parts."),
            may("moments", Kind::Moments(4), "Up to four moments to show, for effects that need moments."),
            may("stand", Kind::Settings, "Only for words: {\"at\": [right, down] from its place in parts of the picture, \"size\": 1, \"turn\": degrees, \"alpha\": 0 to 1, \"light\": 0 to 2, and \"dark\", \"soft\": 0 to 1 how the picture behind is dimmed and blurred}. null puts one back."),
            ONLY,
            LAYER,
        ],
    },
    OpSpec {
        name: "mix",
        say: "A ready-made combination from the mixes of list_looks, as separate effects.",
        fields: &[must("mix", Kind::Words(40), "The key."), FROM, TO],
    },
    OpSpec {
        name: "mark",
        say: "spotlight darkens all but the pointer. highlight darkens all but a box. blur and pixelate hide a box, for private things.",
        fields: &[
            must("kind", Kind::Pick(&MARKS), ""),
            FROM,
            TO,
            may("box", Kind::Area, "[x, y, width, height] in parts of the recorded screen. Needed for all but spotlight."),
            may("strength", Kind::Num(0.0, 1.0), "How much blur or how coarse the pixels."),
            may("dim", Kind::Num(0.0, 1.0), "How dark the rest gets, for spotlight and highlight."),
            may("object", Kind::Id, "For spotlight: the object that stays bright, wherever the pointer is."),
            LAYER,
        ],
    },
    OpSpec {
        name: "camera",
        say: "Where the webcam picture is at one moment. It travels slowly from one such moment to the next: to hold it still, give the same place twice. After the last one it goes back to its layout.",
        fields: &[
            must("at", Kind::At, ""),
            must("spot", Kind::Spot, "[x, y] of its middle in the finished picture."),
            must("size", Kind::Num(0.05, 1.0), "Its size in parts of the picture. 0.2 to 0.3 is usual."),
            may("shape", Kind::Pick(&["layout", "circle", "rounded", "rect"]), ""),
        ],
    },
    OpSpec {
        name: "aspect",
        say: "The shape of the finished video.",
        fields: &[must("shape", Kind::Pick(&ASPECTS), "vertical_9x16 for phones.")],
    },
    OpSpec {
        name: "style",
        say: "How the whole video looks, for all of its length: only the parts that change. read_edit says how it is now.",
        fields: &[
            may("ground", Kind::Part(style::GROUND), "What lies behind the window."),
            may("window", Kind::Part(style::WINDOW), ""),
            may("pointer", Kind::Part(style::POINTER), ""),
            may("clicks", Kind::Part(style::CLICKS), "The small mark on every click."),
            may("subtitles", Kind::Part(style::SUBTITLES), ""),
            may("colours", Kind::Part(style::COLOURS), "The recording's own colours."),
            may("webcam", Kind::Part(style::WEBCAM), ""),
        ],
    },
    OpSpec {
        name: CHANGE,
        say: "Change a block. Give its id and only the fields that change; they are the fields of the op that makes such a block.",
        fields: &[must("id", Kind::Id, "")],
    },
    OpSpec {
        name: "remove",
        say: "Take blocks or objects away. A clip takes its video with it: to undo a split use join.",
        fields: &[must("ids", Kind::Ids, "")],
    },
    OpSpec {
        name: "clear",
        say: "Take away every block of one kind, also the user's own. Only when they asked for a fresh start.",
        fields: &[must("what", Kind::Pick(&CLEARS), "")],
    },
];

pub fn spec(name: &str) -> Option<&'static OpSpec> {
    OPS.iter().find(|o| o.name == name)
}
