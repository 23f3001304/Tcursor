# src-tauri/src/sound/music/mod.rs

Music that is written for one film: a style, a length, a pace, a key, and the moments that matter in it. Nothing is played from a file. `plan` decides the bars, `theory` the notes, `style` holds the eight styles, `play` turns all of it into single notes and hits, `voice` makes their sound, and `mix` puts them together. A minute takes about one second.

## Ask

```rust
pub struct Ask {
    pub style: String,
    pub secs: f32,
    pub bpm: Option<f32>,
    pub key: Option<Key>,
    pub energy: Vec<f32>,
    pub parts: Vec<(f32, Part)>,
    pub hits: Vec<f32>,
    pub take: u32,
}
```

What is asked of a piece. All times are seconds from its start. What is left out is chosen by the style.

## SHORTEST

```rust
pub const SHORTEST: f32 = 3.0;
```

Shorter than this there is no room for a bar and an end.

## Sheet

```rust
pub struct Sheet {
    pub style: &'static Style,
    pub way: Way,
    pub score: Score,
    pub events: Vec<Event>,
    pub bpm: f32,
}
```

Everything that was decided before the first sound was made.

## seed

```rust
fn seed(ask: &Ask) -> u64
```

What the chance of a piece starts from.

## write

```rust
pub fn write(ask: &Ask) -> Option<Sheet>
```

Decides the bars, the key, the chords and every note. Nothing when the style is not known.

## drum_hz

```rust
fn drum_hz(key: Key) -> f32
```

The pitch of the deep drum, which lies on the key of the piece.

## make

```rust
pub fn make(ask: &Ask) -> Option<Stereo>
```

The finished piece at -14 LUFS.
