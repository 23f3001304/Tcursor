# src-tauri/src/sound/music/voice/mod.rs

The instruments.

## Voice

```rust
pub enum Voice {
    Felt,
    Piano,
    Nylon,
    Pizz,
    Upright,
    Rhodes,
    Marimba,
    Kalimba,
    Glass,
    Bell,
    Pluck,
    Stab,
    Pad,
    Strings,
    Air,
    SubBass,
    RoundBass,
    DeepBass,
    PulseBass,
}
```

All of them.

## Note

```rust
pub struct Note {
    pub note: f32,
    pub secs: f32,
    pub loud: f32,
    pub open: f32,
    pub take: u32,
}
```

What a voice is asked for: pitch, length, how loud, how open, and which take.

## Note::chance

```rust
fn chance(&self, name: &str) -> Chance
```

Its own chance.

## Voice::sings

```rust
pub fn sings(self) -> bool
```

Whether it is held, not struck.

## Voice::stops

```rust
pub fn stops(self) -> Option<f32>
```

How fast a struck voice falls silent when it is let go.

## Voice::level

```rust
pub fn level(self) -> f32
```

How much louder or softer it is made, so that all voices are alike.

## Voice::play

```rust
pub fn play(self, n: &Note) -> Stereo
```

Its sound.
