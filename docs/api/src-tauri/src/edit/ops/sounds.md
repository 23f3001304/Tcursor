# src-tauri/src/edit/ops/sounds.rs

The ops on sounds: `AddSound`, `UpdateSound`, `RemoveSound`, `SplitSpeech`, `CaptionSpeech` and `ClearSounds`. What the editor and the AI send is checked here, so a sound in the project can always be made.

## MOST_GAIN

```rust
pub const MOST_GAIN: f32 = 4.0;
```

The loudest a block can be, 12 dB over how it was made.

## MOST_PITCH

```rust
pub const MOST_PITCH: f32 = 24.0;
```

Half tones up or down.

## SoundChange

```rust
pub struct SoundChange {
    pub kind: Option<String>,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub gain: Option<f32>,
    pub fade_in_ms: Option<u32>,
    pub fade_out_ms: Option<u32>,
    pub muted: Option<bool>,
    pub pitch: Option<f32>,
    pub strength: Option<f32>,
    pub take: Option<u32>,
    pub whole: Option<bool>,
    pub layer: Option<u32>,
    pub music: Option<Value>,
    pub speech: Option<Box<Speech>>,
}
```

What can be changed. A field that is missing stays as it is. `music` is laid over the music that is there, and `null` in it lets the style choose again. `speech` puts something new in the place of what was said.

## number

```rust
fn number(v: f32, (lo, hi): (f32, f32)) -> Option<f32>
```

A number within its limits, or nothing when it is none.

## known

```rust
fn known(m: &Music) -> bool
```

Whether the style and the key exist.

## rewritten

```rust
fn rewritten(now: &Music, with: &Value) -> Music
```

Music with a change laid over it. A change that makes no sense is left out.

## fit_length

```rust
fn fit_length(s: &mut SoundItem, was: (u32, u32), dur: u32)
```

Keeps an effect between its shortest and its longest time. Of the two ends the one that was not moved stays.

## change

```rust
fn change(s: &mut SoundItem, with: SoundChange, dur: u32)
```

Changes a sound. Music never becomes an effect.

## without_place

```rust
fn without_place(with: SoundChange) -> SoundChange
```

A change without its times and its speech, for the parts of it that every sound has.

## taken

```rust
fn taken(doc: &EditDoc, music: bool) -> Vec<(u32, u32, u32)>
```

The rows that are in use, for effects or for music.

## add

```rust
fn add(doc: &mut EditDoc, kind: String, start_ms: u32, end_ms: u32, mut with: SoundChange)
```

Adds one. An unknown kind or style adds nothing. With `speech` it adds something that was said.

## apply_sound

```rust
pub fn apply_sound(doc: &mut EditDoc, op: EditOp)
```

Carries out one op.
