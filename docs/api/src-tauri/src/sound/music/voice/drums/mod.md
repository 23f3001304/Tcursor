# src-tauri/src/sound/music/voice/drums/mod.rs

The drums.

## Drum

```rust
pub enum Drum {
    Kick,
    Snare,
    Clap,
    Rim,
    Snap,
    Brush,
    Hat,
    Open,
    Shaker,
    Tambourine,
    Crash,
    Tom,
    Low,
    Wood,
    Clock,
}
```

All of them.

## Kit

```rust
pub enum Kit {
    Round,
    House,
    Dusty,
    Big,
    Light,
}
```

The taste of a set.

## Hit

```rust
pub struct Hit {
    pub kit: Kit,
    pub loud: f32,
    pub take: u32,
    pub tune: f32,
}
```

How a drum is hit. `tune` is the pitch of the deep ones.

## Drum::level

```rust
fn level(self) -> f32
```

How much louder or softer a drum is made, so that all of them are alike.

## Hit::chance

```rust
fn chance(&self, name: &str) -> Chance
```

Its own chance.

## hit

```rust
pub fn hit(drum: Drum, h: &Hit) -> Stereo
```

The sound of a drum.
