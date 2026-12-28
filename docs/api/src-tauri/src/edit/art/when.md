# src-tauri/src/edit/art/when.rs

A moment of a drawing: seconds, or words of the narration with the seconds they came to.

## Cue

```rust
pub struct Cue {
    pub say: String,
    pub nth: usize,
    pub off: f32,
}
```

The words, which time they are said while the drawing stands, and how many seconds after they begin.

## When

```rust
pub struct When {
    pub secs: f32,
    pub cue: Option<Cue>,
}
```

A moment. It is written as a number as before, or as `"clicks #2 +0.3 = 2.4"`. What comes in may leave the seconds away.

## Raw

```rust
enum Raw {
    Secs(f32),
    Says(String),
}
```

The two ways a moment is written.

## Cue::read

```rust
fn read(text: &str) -> Option<Self>
```

Reads `three clicks`, `clicks #2` and `clicks #2 -0.15`.

## When::tidy

```rust
pub fn tidy(&mut self, lo: f32, hi: f32)
```

Keeps the seconds within limits.

## moves

```rust
fn moves(come: &mut Option<Move>, go: &mut Option<Move>, each: Each)
```

Shows the moments of one movement.

## within

```rust
fn within(p: &mut Part, each: Each)
```

Shows the moments of a part, of what lies in it, and of its own drawing. That drawing counts from when its part comes, but a word of the narration is counted from the outer one, so its seconds are shown that way and put back.

## whens

```rust
pub fn whens(&mut self, each: Each)
```

Shows every moment of a drawing: how parts come and go, what the camera does, marks, felt pens and every value with keys. For a part that leaves it also says how long that takes, because its seconds count from the end.
