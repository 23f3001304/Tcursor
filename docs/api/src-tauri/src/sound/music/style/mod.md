# src-tauri/src/sound/music/style/mod.rs

What a style is, and the list of all eight. The styles themselves are plain data: `soft` holds the calm ones, `beat` the ones with drums.

## Role

```rust
pub enum Role {
    Chord,
    Each(&'static [usize]),
    Low,
    Held,
    Tune(&'static [&'static str]),
}
```

How a player treats the chord.

## Layer

```rust
pub struct Layer {
    pub voice: Voice,
    pub role: Role,
    pub steps: [&'static str; 3],
    pub choir: Choir,
    pub from: f32,
    pub to: f32,
    pub db: f32,
    pub pan: f32,
    pub group: Group,
}
```

One player: its voice, its rhythm at three levels of energy, its range, and when it plays.

## Beat

```rust
pub struct Beat {
    pub drum: Drum,
    pub steps: [&'static str; 3],
    pub from: f32,
    pub db: f32,
    pub pan: f32,
}
```

One drum with its three rhythms.

## Strip

```rust
pub struct Strip {
    pub db: f32,
    pub tint: &'static [Shape],
    pub way: f32,
    pub room: f32,
    pub echo: f32,
    pub wide: f32,
}
```

One group in the mix.

## Style

```rust
pub struct Style {
    pub key: &'static str,
    pub pace: (f32, f32, f32),
    pub minor: bool,
    pub homes: &'static [i32],
    pub main: &'static [&'static str],
    pub other: &'static [&'static str],
    pub close: &'static str,
    pub bars: usize,
    pub swing: f32,
    pub kit: Kit,
    pub beats: &'static [Beat],
    pub layers: &'static [Layer],
    pub fill: Option<(Drum, &'static str)>,
    pub big: f32,
    pub room: Room,
    pub echo_beats: f32,
    pub mix: [Strip; 6],
    pub dark: f32,
}
```

Everything about a style.

## styles

```rust
pub fn styles() -> [&'static Style; 8]
```

All of them, in the order of the catalogue.

## named

```rust
pub fn named(key: &str) -> Option<&'static Style>
```

The one with this key.
