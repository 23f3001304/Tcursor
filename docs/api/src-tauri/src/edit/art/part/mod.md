# src-tauri/src/edit/art/part/mod.rs

One part of a drawing. A part stands in a box: `x`, `y` is its top left corner and `w`, `h` its size, in units of the sheet. The parts inside of a group count from the group's `x`, `y`. What is missing is as usual for its kind (`export/looks/ink/art/places.md`).

## chart

What a chart part shows. See `chart.md`.

## kinds

The kinds of parts, fills, line ends and copies. See `kinds.md`.

## letters

What only counts for words. See `letters.md`.

## moves

How a part comes and goes. See `moves.md`.

## stage

What counts for stages and solid things. See `stage.md`.

## none

Whether an optional field is empty, so that it is not written.

## Part

```rust
pub struct Part {
    pub id: String,
    pub kind: Kind,
    pub x: Option<Num>,
    pub y: Option<Num>,
    pub w: Option<Num>,
    pub h: Option<Num>,
    pub turn: Option<Num>,
    pub tip: Option<Num>,
    pub flip: Option<Num>,
    pub scale: Option<Num>,
    pub alpha: Option<Num>,
    pub about: Option<[f32; 2]>,
    pub along: String,
    pub way: Option<Num>,
    pub fill: Option<Fill>,
    pub line: String,
    pub thick: Option<Num>,
    pub dash: Option<[f32; 2]>,
    pub round: Option<Num>,
    pub shade: f32,
    pub glow: f32,
    pub soft: Option<Num>,
    pub draw: Option<Num>,
    pub part: Option<Num>,
    pub points: Vec<Spot>,
    pub curve: Vec<String>,
    pub d: String,
    pub into: String,
    pub morph: Option<Num>,
    pub tips: [Tip; 2],
    pub from: String,
    pub to: String,
    pub bend: Way,
    pub paper: Paper,
    pub text: String,
    pub size: Option<Num>,
    pub font: String,
    pub weight: Option<Num>,
    pub side: Option<Side>,
    pub letters: Letters,
    pub icon: String,
    pub asset: String,
    pub play: Option<Num>,
    pub chart: Option<Plot>,
    pub art: Option<Box<Art>>,
    pub shown: Shown,
    pub solid: Solid,
    pub data: String,
    pub many: Option<Many>,
    pub come: Option<Move>,
    pub go: Option<Move>,
    pub clip: bool,
    pub parts: Vec<Part>,
}
```

Place and pose:

- `id`: unique in the drawing. A part without one gets the kind and a number, such as `box1`.
- `x`, `y`, `w`, `h`: the box.
- `turn`, `tip`, `flip`: degrees. `turn` is like a wheel, `tip` over its top, `flip` around its side.
- `scale`: 0 to 100. At 0 the part is not drawn.
- `alpha`: 0 to 1. A group's opacity reaches its parts.
- `about`: the point it turns around and grows from, in the units its place is in. Without it, its own middle.
- `along`, `way`: it rides on the line of the part with the id `along`, at `way` from 0 to 1 of that line.

Paint:

- `fill`: a colour or a run of colours. `line`: the colour of its outline, empty for none. `thick`: the width of the line.
- `dash`: the length of the dashes and of the gaps, both above 0.
- `round`: the radius of corners.
- `shade`: a soft shadow, 0 to 1. `glow`: light around it, 0 to 1. `soft`: a soft edge of a box, in units.
- `draw`: how much of its line is drawn, 0 to 1. `part`: how much of an oval there is, clockwise from the top.

Shape:

- `points`: the corners of a `line`, at most 400, counted from `x`, `y`. Each of their numbers can move.
- `curve`: instead of them, two formulas for how far across and how far down, in which `u` goes from 0 at the start of the line to 1 at its end (`export/looks/ink/art/draw/way.md`). A third one makes it a band: how far down its other edge lies. With a fourth one the last two are the way of that edge across and down.
- `d`: the outline of a `path`, as in SVG.
- `into`, `morph`: a second outline and how far `d` has turned into it, 0 to 1.
- `tips`: what stands at the begin and at the end of a line.
- `from`, `to`, `bend`: the two parts a `link` joins and the shape of its way.

Words, signs, pictures and charts:

- `text`: at most 400 characters. Braces are filled for every frame (`export/looks/ink/art/draw/words/said.md`).
- `size`: the height of letters. `font`, `weight`, `side`: the letters and where `x` lies in a line.
- `letters`: how wide they are cut, how far they lean, words in stars and the caret (`letters.md`), flat in the part.
- `icon`: the name of a sign. `row` takes the one of the copy's row.
- `asset`: the id of something on the shelf. `play`: the second of its movement. Without it, it plays from when the part comes.
- `chart`: what a chart shows.
- `art`: the drawing of a part of the kind `graphic`, with its own tables, colours, ids and camera. Its time begins when the part comes.
- `shown`: what a picture shows, its tint and its marks (`film.md`), flat in the part.
- `solid`: the keys of stages and solid things (`stage.md`), flat in the part.

Copies, coming and going, groups:

- `data`: the table that its formulas and those of its parts read. Without it that is the table of `many`, or the first one.
- `many`: the part again and again.
- `come`, `go`: how it comes and leaves.
- `clip`: nothing of a group's parts is seen outside of its box.
- `parts`: the parts of a group.

## Part::band

```rust
pub fn band(&self) -> bool
```

Whether it is a line with two edges and what lies between them.

## Part::numbers

```rust
pub fn numbers(&mut self) -> Vec<(&'static str, &mut Num, f32, f32)>
```

Every `Num` the part has, with its key and the range it is kept in. A new `Num` field must be listed here, or it is neither tidied nor checked.
