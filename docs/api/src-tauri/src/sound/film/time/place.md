# src-tauri/src/sound/film/time/place.rs

Lays the sounds of a project on that clock.

## Placed

```rust
pub struct Placed<'a> {
    pub item: &'a SoundItem,
    pub at: f64,
    pub secs: f64,
}
```

One sound at its place.

## length

```rust
fn length(e: &Entry, s: &SoundItem) -> f64
```

The length of an effect, within what the catalogue allows.

## effects

```rust
fn effects<'a>(s: &'a SoundItem, e: &Entry, clock: &FilmClock) -> Vec<Placed<'a>>
```

Lays an effect by its strongest moment and keeps its length, so it stays with its movement when the clip is played faster. One that fills its block becomes as long as the block is shown.

## music

```rust
fn music<'a>(s: &'a SoundItem, clock: &FilmClock) -> Option<Placed<'a>>
```

The stretch of a piece of music: from the first to the last moment of its block, or the whole film.

## speech

```rust
fn speech<'a>(s: &'a SoundItem, own: &Speech, clock: &FilmClock) -> Vec<Placed<'a>>
```

Something that was said: where its block begins in the film, for its own length.

## placed

```rust
pub fn placed<'a>(sounds: &'a [SoundItem], clock: &FilmClock) -> Vec<Placed<'a>>
```

Everything that can be heard.
