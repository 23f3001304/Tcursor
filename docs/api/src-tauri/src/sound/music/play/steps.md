# src-tauri/src/sound/music/play/steps.rs

Reads the rhythms of the styles, which are written as lines of sixteen signs.

## Step

```rust
pub struct Step {
    pub at: usize,
    pub held: usize,
    pub sign: char,
    pub loud: f32,
}
```

One sign: where it stands, how long it is held, how loud it is.

## read

```rust
pub fn read(line: &str, bar: usize) -> Vec<Step>
```

Reads the line for one bar.

## beat_of

```rust
pub fn beat_of(step: usize, swing: f32) -> f32
```

Where a sixteenth falls, with swing.
