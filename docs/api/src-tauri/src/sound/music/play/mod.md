# src-tauri/src/sound/music/play/mod.rs

From a plan to single notes and hits.

## Group

```rust
pub enum Group {
    Drums,
    Bass,
    Keys,
    Bed,
    Tune,
    Air,
}
```

The groups of the mix.

## GROUPS

```rust
pub const GROUPS: [Group; 6] = ..;
```

All of them, in the order of `Style::mix`.

## What

```rust
pub enum What {
    Note {
        voice: Voice,
        note: i32,
        secs: f32,
        open: f32,
    },
    Drum(Drum),
    Effect(&'static str, f32),
}
```

What sounds: a note, a drum, or one of the film's own effects.

## Event

```rust
pub struct Event {
    pub at: f32,
    pub group: Group,
    pub what: What,
    pub loud: f32,
    pub db: f32,
    pub pan: f32,
    pub take: u32,
}
```

Something that sounds at a moment.
