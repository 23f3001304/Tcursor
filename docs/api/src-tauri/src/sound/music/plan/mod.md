# src-tauri/src/sound/music/plan/mod.rs

How a piece is divided.

## Part

```rust
pub enum Part {
    Intro,
    Build,
    Main,
    Break,
    End,
}
```

What a stretch does in the film.

## Bar

```rust
pub struct Bar {
    pub at: f32,
    pub beat: f32,
    pub beats: f32,
    pub part: Part,
    pub energy: f32,
    pub first: bool,
    pub fill: bool,
    pub hit: bool,
    pub into: usize,
    pub turn: bool,
}
```

One bar: where it starts, how many beats it has, how long they are, and how much goes on in it.

## Bar::time

```rust
pub fn time(&self, beats: f32) -> f32
```

The time of a beat in it.

## Bar::end

```rust
pub fn end(&self) -> f32
```

Where it ends.

## Way

```rust
pub struct Way {
    pub bars: Vec<Bar>,
    pub end: f32,
    pub secs: f32,
    pub loose: Vec<f32>,
}
```

All bars, the moment of the last chord, and the moments that are struck although no bar begins there.
