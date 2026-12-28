# src-tauri/src/edit/sound.rs

One added sound of a project: an effect that TCursor makes, or music. The TypeScript twin is `src/shared/sound/types.ts`.

## MUSIC

```rust
pub const MUSIC: &str = "music";
```

The kind of a block that is music.

## DEFAULT_STRENGTH

```rust
pub const DEFAULT_STRENGTH: f32 = 0.6;
```

The usual strength of an effect.

## PartAt

```rust
pub struct PartAt {
    pub at_ms: u32,
    pub part: Part,
}
```

A part of the music and the moment of the recording where it begins.

## Music

```rust
pub struct Music {
    pub style: String,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Vec<f32>,
    pub parts: Vec<PartAt>,
    pub hits: Vec<u32>,
}
```

What the music should be. What is missing is chosen by the style.

## SoundItem

```rust
pub struct SoundItem {
    pub id: String,
    pub start_ms: u32,
    pub end_ms: u32,
    pub kind: String,
    pub gain: f32,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    pub muted: bool,
    pub pitch: f32,
    pub strength: f32,
    pub take: u32,
    pub whole: bool,
    pub layer: u32,
    pub music: Option<Box<Music>>,
    pub speech: Option<Box<Speech>>,
}
```

One block. Fields that were never changed are not written to `edit.json`.

- `kind` - *a key of `sound/catalog.json`, or `music`.*

- `gain` - *1 is as loud as it was made: music at -14 LUFS, effects at their own level.*

- `take` - *which of its many ways to sound it is.*

- `whole` - *only for music: from the first to the last picture, however long the film gets.*

- `layer` - *the row. Effects, music and what was said have rows of their own.*
- `speech` - *what was said, for the kind `speech` (`edit/speech.md`).*

## SoundItem::new

```rust
pub fn new(id: String, kind: String, start_ms: u32, end_ms: u32) -> Self
```

A sound with the usual values.

## SoundItem::is_music

```rust
pub fn is_music(&self) -> bool
```

Whether it is music.

## SoundItem::is_speech

```rust
pub fn is_speech(&self) -> bool
```

Whether it was said for the film.

## SoundItem::moved

```rust
pub fn moved(&mut self, to: &impl Fn(u32) -> u32) -> bool
```

Puts its times, and those of its music, through `to`. False when nothing of it is left.
