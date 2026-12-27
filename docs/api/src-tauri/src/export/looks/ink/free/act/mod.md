# src-tauri/src/export/looks/ink/free/act/mod.rs

Where each letter of a text is at a given time. A letter has four poses, one for itself and one each for its word, line and the whole text, and they are applied one inside the other.

Letters start at the pose `from`. Each step takes them to its pose `to` with its own timing, order and easing (`ease.rs`); waves (`waves.rs`) and formulas (`play.rs`) are added on top. A pose is a list of numbers (`at.rs`), so two poses can be mixed.

## KINDS

```rust
pub const KINDS: usize = 4;
```

Letter, word, line and all.

## Four

```rust
pub type Four = [At; KINDS];
```

The poses of a letter and of what it belongs to, indexed by `By`.

## place

```rust
pub fn place(b: &Bit, by: By, i: usize) -> usize
```

Which letter, word or line this letter is in, counted as `by` counts.

## plain

```rust
pub fn plain(word: &str) -> String
```

A word in small letters and without its signs, for telling words apart by what they say.

## takes

```rust
pub fn takes(who: &Who, b: &Bit, nth: usize, first_word: usize, said: &[String]) -> bool
```

Whether a step, wave, formula or mark applies to this letter. `said` is what each word says (`Set::said`). Word numbers count over the whole text, also when words are shown one by one.

## turn

```rust
fn turn(order: Order, i: usize, n: usize, nth: usize) -> f32
```

When part `i` of `n` starts, as a share of the spread, according to the order.

## Move

```rust
struct Move<'a> { .. }
```

One step with its times on the clock of the text and a start time for each letter that takes part.

## Score

```rust
pub struct Score<'a> {
    pub hand: Hand,
    pub recuts: bool,
    pub rooms: bool,
    pub first_word: usize,
    pub come: f32,
    pub go: f32,
    pub len: f32,
    ..
}
```

The whole movement of one text or word. `hand` is the pointer and last click for formulas, `recuts` says that weight or width change (so letters have to be reshaped every frame), `rooms` that the line closes up or opens somewhere, `first_word` is the number of its first word in the whole text, `come` is when all has arrived and `go` when leaving begins.

## long

```rust
fn long(s: &Step) -> f32
```

A step's delay, duration and spread together.

## needs

```rust
pub fn needs(w: &Words) -> [f32; 2]
```

The seconds the text needs to come in and to leave.

## recuts

```rust
fn recuts(w: &Words) -> bool
```

Whether any pose, wave or formula changes weight or width.

## rooms

```rust
fn rooms(w: &Words) -> bool
```

Whether any of them changes how much room something takes.

## Score::of

```rust
pub fn of(w: &'a Words, set: &Set, len: f32, first_word: usize) -> Score<'a>
```

Prepares the movement for letters that were set, over `len` seconds. In a block too short for coming and leaving, all step times are shortened.

## Score::begins

```rust
fn begins(&self, w: &Words, i: usize, places: &[usize; KINDS]) -> Four
```

The poses before any step has started. A letter that no incoming step takes is in place from the start.

## Score::at

```rust
pub fn at(&self, i: usize, t: f32) -> Four
```

The poses of letter `i` at `t` seconds. A step also brings the other three kinds back to rest.
