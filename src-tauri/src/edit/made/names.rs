use super::Made;

// What the formulas of an effect can count with. Lengths are in picture heights, so an effect looks the same
// at every size; y goes down; times are in seconds.

// Known everywhere. `t` since the effect began, `left` until it ends, `len` both; `k` goes from 0 to 1 over
// the block and `p` from 0 to 1 while it comes in and back while it leaves; `s` is its strength. `w` is
// how wide the picture is. Then the pointer and its speed, the last click and how long ago it was
// (100 when there was none), the click before that, how many there were, the middle and the size of the
// chosen area (the box of the words on a text, else the whole window when none is chosen), the size of the
// window, how far the camera zooms, the number of the picture, how round the window's corners are, how large
// the letters of a text are set, the middle of the window, the brightness of the text (1 as usual), and the size
// of a pixel.
pub const EVERY: [&str; 32] = [
    "t",
    "left",
    "len",
    "p",
    "k",
    "s",
    "w",
    "px",
    "py",
    "vx",
    "vy",
    "cx",
    "cy",
    "ca",
    "lx",
    "ly",
    "la",
    "cn",
    "ax",
    "ay",
    "aw",
    "ah",
    "ww",
    "wh",
    "zoom",
    "frame",
    "wr",
    "em",
    "win_x",
    "win_y",
    "text_light",
    "one_px",
];

// Known only to an effect with a word of its own: how many letters it has, the middle and half the size of the
// largest hole in it (as in an O; without one, a dot or the widest place of its ink), and the middle and the
// radius of the largest circle in its ink. The chosen area is then the box of the word, which lies in the middle
// of the picture.
pub const WORD: [&str; 8] = [
    "word_n", "hole_x", "hole_y", "hole_w", "hole_h", "stem_x", "stem_y", "stem_r",
];

// Known only to an effect with a flash of its own: how bright it is now, after the guard has looked at it.
pub const FLASH: [&str; 1] = ["flash"];

// What the formula of that flash can count with. It has to be known ahead of time for the whole film, so it
// knows nothing about the pointer or the clicks.
pub const FLASH_KNOWS: [&str; 8] = ["t", "left", "len", "p", "k", "s", "w", "frame"];

pub fn everywhere(m: &Made) -> Vec<&'static str> {
    let flash: &[&str] = if m.flashes() { &FLASH } else { &[] };
    let word: &[&str] = if m.word.is_some() { &WORD } else { &[] };
    with(&[&EVERY, flash, word], &[])
}

// A point of the picture: its place from the middle, the same from 0 to 1 from the top left, where it lies
// on the window from 0 to 1, how far it is from the edge of the window and from the edge of the chosen
// area (negative inside).
pub const POINT: [&str; 8] = ["x", "y", "u", "v", "wx", "wy", "edge", "near"];

// What the picture shows at this point after it was moved and blurred, and how much of the words is there.
pub const SEEN: [&str; 5] = ["red", "green", "blue", "bright", "ink"];

// A corner of a sheet: how far along it from 0 to 1, the number of the sheet, how many there are, a chance
// of its own, and where it would be if it lay flat in the middle.
pub const CORNER: [&str; 7] = ["u", "v", "i", "n", "r", "fx", "fy"];

// The same for a point on the finished sheet: where it is, 1 on its front and -1 on its back, and how far it is from
// the edge of the window as it is seen (negative inside).
pub const ON_SHEET: [&str; 5] = ["x", "y", "z", "face", "win_edge"];

pub fn with<'a>(sets: &[&[&'a str]], more: &[&'a str]) -> Vec<&'a str> {
    let all = sets.iter().flat_map(|s| s.iter().copied());
    all.chain(more.iter().copied()).collect()
}
