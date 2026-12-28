# src-tauri/src/export/looks/ink/free/set/mod.rs

Sets the words of a free text into lines around 0, 0, and gives each thing that moves as one letter its place.

`said.rs` reads the typed text into runs (accent, counting numbers). `typed.rs` measures them and breaks them into lines of about equal length, or `block.rs` makes all lines equally long by choosing the font width. `stand.rs` places the letters, `flow.rs` reshapes lines when weight, width or room change, and `path.rs` bends the lines onto a wave, arc or circle.

## Bit

```rust
pub struct Bit {
    pub block: usize,
    pub on: Range<usize>,
    pub mid: [f32; 2],
    pub wide: f32,
    pub takes: f32,
    pub aside: f32,
    pub size: f32,
    pub word: usize,
    pub line: usize,
    pub accent: bool,
    pub count: Option<(usize, usize)>,
    pub own: Option<Glyph>,
}
```

Everything that moves as one letter: a letter with its accents, or letters that hang together. `mid` is the middle of its place in the line and `takes` how much of the line that is, which is its own width unless something closes up. `aside` is how far beside that place it is drawn. `count` is the number it belongs to and how many digits stand after it. `own` is set only for a letter of the variable font that can be recut.

## Row

```rust
pub struct Row {
    pub on: [f32; 4],
    pub bits: Range<usize>,
}
```

One line: its box and its letters.

## Set

```rust
pub struct Set {
    pub blocks: Vec<Block>,
    pub bits: Vec<Bit>,
    pub rows: Vec<Row>,
    pub counts: Vec<Count>,
    pub words: usize,
    pub said: Vec<String>,
    pub wide: f32,
    pub high: f32,
    pub size: f32,
}
```

The set text. There is one block per run of one style, and `size` is the plain letter size after everything was made to fit. `said` is what the words say (`act::plain`), empty when they cannot be told apart.

## said

```rust
fn said(lines: &[Vec<Run>]) -> Vec<String>
```

The words of all lines, joined where a run ends inside a word.

## font

```rust
pub fn font(name: &str, a: Axes) -> Font
```

`classic`, `typewriter` or `poster`; any other name is the variable font cut to `a`.

## axes

```rust
fn axes(f: &Face) -> Axes
```

The font axes of a face.

## style

```rust
pub fn style(f: &Face) -> Style
```

The style of the plain words.

## accented

```rust
fn accented(f: &Face, a: &Accent) -> Style
```

The style of accent words: what the accent sets, else as the plain words.

## Set::of

```rust
pub fn of(lines: &[Vec<Run>], w: &Words, [wide, high]: [f32; 2]) -> Set
```

Sets the lines into a room of `wide` by `high` units. A word longer than a line makes the letters smaller, and is only split when they would become too small to read (`READABLE`), and if all lines together are too high everything is scaled down.

## Set::kept

```rust
pub fn kept(lines: &[Vec<Run>], w: &Words, room: [f32; 2]) -> Set
```

The same in as many lines as they need to keep their size. Words stay apart when their letters are set close.

## Set::with

```rust
fn with(lines: &[Vec<Run>], w: &Words, room: [f32; 2], airy: bool, fit: impl FnOnce(&[Typed]) -> Vec<Fit>) -> Set
```

What both share: `fit` says how large the letters are and where the lines break. With `airy`, close letters leave the words apart.
