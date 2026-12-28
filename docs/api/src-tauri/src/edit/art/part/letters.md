# src-tauri/src/edit/art/part/letters.rs

What only counts for the words of a part. All of it lies in the part itself when it is written.

## Star

```rust
pub struct Star {
    pub font: String,
    pub weight: Option<u16>,
    pub stretch: Option<f32>,
    pub size: f32,
    pub fill: Option<Fill>,
    pub mark: String,
    pub at: When,
    pub secs: f32,
}
```

What is different about words in *stars*. `mark` is the colour of a felt pen that runs over them: it sets off `at` seconds after the words did and takes `secs`. What is missing stays as in the rest.

## Letters

```rust
pub struct Letters { pub stretch: Option<Num>, pub slant: Option<Num>, pub space: Option<Num>, pub leap: Option<f32>, pub level: Level, pub even: bool, pub star: Option<Star>, pub ring: Option<Num>, pub caret: Option<Num> }
```

`stretch` is how wide the rounded letters are cut, in percent, and `slant` how far they lean, in degrees. `space` is added after a letter and `leap` is the height of a line, in ems. The first three can move; a formula of `stretch` or `slant` may name `u`, the place of a letter in its text. `level` says where the lines stand in their height, or around `y` without one. `even` makes all figures as wide as each other, for columns of numbers and for one that counts. `ring` is how large the circle is that the words run around, from its middle at x, y: above 0 the line stands on top of it, below 0 on its lower half, read from the left to the right. `caret` is how much is seen of the line where the next letter would be typed.

## Level

```rust
pub enum Level { Top, Middle, Bottom }
```

A headline with `top` hangs from its upper edge, however many lines it has. `Middle` is the default.

## Level::above

```rust
pub fn above(self) -> f32
```

The share of the height left over above the lines: 0, a half or all of it.

## Letters::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

The values that can move, with their bounds.

## Letters::tidy

```rust
pub fn tidy(&mut self)
```

Brings everything into its bounds.
