#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fun {
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    Less,
    More,
    If,
    Sin,
    Cos,
    Tan,
    Atan,
    Abs,
    Sign,
    Floor,
    Ceil,
    Round,
    Fract,
    Sqrt,
    Exp,
    Log,
    Pow,
    Mod,
    Min,
    Max,
    Clamp,
    Mix,
    Step,
    Smoothstep,
    Length,
    Rand,
    Noise,
    Fbm,
    Ease,
    Spring,
    Bounce,
    Pulse,
    Out,
    Into,
    Snap,
    RotX,
    RotY,
    Box,
    Seg,
    Fill,
    Dither,
    Cells,
    Cell,
    Glyph,
    CharAt,
    // What a picture shows at a place. Only a formula that works on a picture knows these.
    Red,
    Green,
    Blue,
    Lum,
    Word,
    Next,
    InkEdge,
    InkSoft,
    InkMost,
    InkMean,
    BlueNoise,
    NearestTone,
    EdgeWay,
    EdgeMuch,
    SortRun,
    PastRed,
    PastGreen,
    PastBlue,
    PastLum,
    WasRed,
    WasGreen,
    WasBlue,
    WasLum,
    ToneRed,
    ToneGreen,
    ToneBlue,
}

use Fun::*;

// Every function by its name, with the fewest and the most values it takes.
pub const FUNS: [(&str, Fun, usize, usize); 45] = [
    ("if", If, 3, 3),
    ("sin", Sin, 1, 1),
    ("cos", Cos, 1, 1),
    ("tan", Tan, 1, 1),
    ("atan", Atan, 1, 2),
    ("atan2", Atan, 2, 2),
    ("abs", Abs, 1, 1),
    ("sign", Sign, 1, 1),
    ("floor", Floor, 1, 1),
    ("ceil", Ceil, 1, 1),
    ("round", Round, 1, 1),
    ("fract", Fract, 1, 1),
    ("sqrt", Sqrt, 1, 1),
    ("exp", Exp, 1, 1),
    ("log", Log, 1, 1),
    ("pow", Pow, 2, 2),
    ("mod", Mod, 2, 2),
    ("min", Min, 2, 2),
    ("max", Max, 2, 2),
    ("clamp", Clamp, 1, 3),
    ("mix", Mix, 3, 3),
    ("step", Step, 2, 2),
    ("smoothstep", Smoothstep, 3, 3),
    ("length", Length, 2, 2),
    ("rand", Rand, 1, 2),
    ("noise", Noise, 1, 2),
    ("fbm", Fbm, 1, 2),
    // From 0 to 1 while the value goes from 0 to 1: softly, with a swing, with a bounce.
    ("ease", Ease, 1, 1),
    ("spring", Spring, 1, 1),
    ("bounce", Bounce, 1, 1),
    // 1 where the value is `at`, 0 when it is `wide` or more away from it.
    ("pulse", Pulse, 3, 3),
    ("lerp", Mix, 3, 3),
    // The same way with a fast start and a long rest, with a slow start, and slow at both ends.
    ("out", Out, 1, 1),
    ("into", Into, 1, 1),
    ("snap", Snap, 1, 1),
    // Where a place is after a turn around 0, in radians.
    ("rot_x", RotX, 3, 3),
    ("rot_y", RotY, 3, 3),
    // How far a place is from the edge of a box around 0 (half its width, half its height, corner) and
    // from a line between two points. It is negative inside the box.
    ("box", Box, 4, 5),
    ("seg", Seg, 6, 6),
    // 1 inside such an edge and 0 outside of it. The second value makes the edge soft.
    ("fill", Fill, 1, 2),
    // The threshold of a printer's grid, 0 to 1, for whole numbers.
    ("dither", Dither, 2, 2),
    // Cells of all shapes, about 1 wide: how far the middle of the nearest one is, and its own chance.
    ("cells", Cells, 2, 2),
    ("cell", Cell, 2, 2),
    // A sign from a small machine font: how full it is from 0 to 1, and the place in it from 0 to 1.
    ("glyph", Glyph, 3, 3),
    // The digits and then the letters of the same font: the number of the sign, and the place in it from 0 to 1.
    ("char_at", CharAt, 3, 3),
];

// Red, green, blue, brightness, how much of the words there is, and the brightness of the next clip. The
// third value is how far around the place is looked. `ink_edge` is how far the place is from the edge of the words,
// as far as the third value, and negative inside of them; `ink_soft` how much of them lies around it. The last two
// go along a line from one place to another: the most there is on the way, and as much as there is on the whole.
pub const PICTURE: [(&str, Fun, usize, usize); 26] = [
    ("red", Red, 2, 3),
    ("green", Green, 2, 3),
    ("blue", Blue, 2, 3),
    ("lum", Lum, 2, 3),
    ("word", Word, 2, 3),
    ("next", Next, 2, 3),
    ("ink_edge", InkEdge, 3, 3),
    ("ink_soft", InkSoft, 3, 3),
    ("ink_most", InkMost, 4, 4),
    ("ink_mean", InkMean, 4, 4),
    // A threshold from 0 to 1 for whole numbers, like `dither` but without a pattern.
    ("blue_noise", BlueNoise, 2, 2),
    // Which of the effect's own colours is nearest to a colour, for `tone`. With a threshold the two that mix
    // best into it take turns.
    ("nearest_tone", NearestTone, 3, 4),
    // Which way the edges around a place run, as an angle, and how strong they are from 0 to 1. The third value is how
    // coarse the look is.
    ("edge_way", EdgeWay, 3, 3),
    ("edge_much", EdgeMuch, 3, 3),
    // Rows of pixels between two brightnesses, sorted from dark to light along a direction: how far along it
    // the pixel that belongs here is.
    ("sort_run", SortRun, 6, 6),
    // The picture some seconds ago.
    ("past_red", PastRed, 3, 3),
    ("past_green", PastGreen, 3, 3),
    ("past_blue", PastBlue, 3, 3),
    ("past_lum", PastLum, 3, 3),
    // The picture before the first part of this effect.
    ("was_red", WasRed, 2, 3),
    ("was_green", WasGreen, 2, 3),
    ("was_blue", WasBlue, 2, 3),
    ("was_lum", WasLum, 2, 3),
    // One of the effect's own colours by its number, from 0 on.
    ("tone_red", ToneRed, 1, 1),
    ("tone_green", ToneGreen, 1, 1),
    ("tone_blue", ToneBlue, 1, 1),
];

impl Fun {
    // Whether the result depends on a picture, which only a shader can see.
    pub fn looks(self) -> bool {
        PICTURE.iter().any(|f| f.1 == self)
    }
}
