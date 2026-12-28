# src-tauri/src/export/looks/ink/free/set/typed.rs

Measures one typed line in ems of the plain letters and finds its line breaks.

## Held

```rust
pub struct Held {
    pub run: usize,
    pub words: Range<usize>,
    pub wide: f32,
    pub gap: f32,
}
```

Words of one run that a line break may not part. A negative `gap` means they are stuck to what is before them.

## Piece

```rust
pub struct Piece {
    pub text: Text,
    pub k: f32,
    pub accent: bool,
    pub gap: bool,
    pub count: Option<usize>,
}
```

One run as shaped text, with its size factor.

## Broken

```rust
pub type Broken = Vec<(Range<usize>, f32)>;
```

Lines as ranges of `Held` and their widths.

## Typed

```rust
pub struct Typed {
    pub pieces: Vec<Piece>,
    pub held: Vec<Held>,
    pub back: bool,
    pub airy: bool,
}
```

One typed line. `back` says it reads from the right.

## SMALLEST_LINE

```rust
const SMALLEST_LINE: f32 = 0.78;
```

The smallest share of the wanted size that is accepted to keep a line unbroken.

## Typed::of

```rust
pub fn of(runs: &[Run], w: &Words, counts: &mut Vec<Count>) -> Typed
```

Shapes the runs and collects their counting numbers into `counts`.

## Typed::air

```rust
pub fn air(&mut self)
```

Words stay apart although their letters are set close. Call `hold` afterwards.

## Typed::hold

```rust
pub fn hold(&mut self, plain: Style)
```

Works out the unbreakable groups and gaps. Call it again after the text was split.

## Typed::next

```rust
pub fn next(&self, from: usize) -> (usize, f32)
```

The next place where a line may break, and the width up to it.

## Typed::widest

```rust
pub fn widest(&self) -> f32
```

The widest part that cannot be broken.

## Typed::broken

```rust
pub fn broken(&self, most: f32) -> Broken
```

Fills lines of at most `most` ems, one after the other.

## Typed::even

```rust
pub fn even(&self, most: f32) -> Broken
```

As many lines as `broken` needs, with lengths as equal as possible.

## Typed::places

```rust
pub fn places(&self, on: Range<usize>) -> Vec<(usize, usize, f32)>
```

For each word of a line: its run, number and left edge, placed in the order the eye reads mixed directions.

## Typed::tall

```rust
pub fn tall(&self, on: Range<usize>) -> f32
```

The height of a line, from its largest run.

## Fit

```rust
pub struct Fit {
    pub size: f32,
    pub lines: Broken,
}
```

The letter size in page units and the lines.

## fitted

```rust
pub fn fitted(all: &[Typed], f: &Face, wide: f32, ring: bool) -> Vec<Fit>
```

One size for all typed lines, chosen so the longest line fits; if it would become much smaller than wanted it wraps instead (a ring never wraps). With `fill` each line gets its own size to fill the width.

## kept

```rust
pub fn kept(all: &[Typed], f: &Face, wide: f32) -> Vec<Fit>
```

Another line comes before smaller letters. They only get smaller when a word is wider than the room.
