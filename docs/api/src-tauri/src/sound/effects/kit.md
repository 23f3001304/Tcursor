# src-tauri/src/sound/effects/kit.rs

What several effects share.

## Make

```rust
pub struct Make {
    pub secs: f32,
    pub pitch: f32,
    pub strength: f32,
    pub take: u32,
}
```

What can be asked of a sound: its length, half tones up or down, strength, and which of its takes.

## Make::len

```rust
pub fn len(&self) -> usize
```

Its length in samples.

## Make::up

```rust
pub fn up(&self) -> f32
```

The factor for its pitches.

## Make::chance

```rust
pub fn chance(&self, name: &str) -> Chance
```

Its own chance, from its name and its take.

## Make::by

```rust
pub fn by(&self, soft: f32, strong: f32) -> f32
```

A value between soft and strong.

## swell

```rust
pub fn swell(t: f32, top: f32, rise: f32, leave: f32) -> f32
```

A curve that is 0 at both ends and 1 at its top.

## over

```rust
pub fn over(t: f32, top: f32, [a, b, c]: [f32; 3]) -> f32
```

A pitch that goes from one value over a second one to a third.

## Blow

```rust
pub struct Blow {
    pub hz: f32,
    pub q: f32,
    pub loud: f32,
    pub pan: f32,
}
```

Moving air at one moment: its colour, how loud, and where it is.

## blow

```rust
pub fn blow(n: usize, chance: &mut Chance, wide: f32, of: impl Fn(f32) -> Blow) -> Stereo
```

Noise whose colour, loudness and place move. It is the base of all whooshes.

## Wander

```rust
pub struct Wander {
    at: Vec<f32>,
    hz: f32,
}
```

A line that wanders between -1 and 1.

## Wander::new

```rust
pub fn new(chance: &mut Chance, secs: f32, hz: f32) -> Self
```

Made from chance, for a length and a speed.

## Wander::at

```rust
pub fn at(&self, secs: f32) -> f32
```

Its value at a moment.

## in_room

```rust
pub fn in_room(x: &mut Stereo, secs: f32, much: f32)
```

Puts a sound into a room.

## level

```rust
pub fn level(x: &mut Stereo, peak_db: f32)
```

Sets the highest point.

## let_go

```rust
pub fn let_go(x: &mut Stereo, part: f32)
```

Lets what still rings near the end go out over a part of the length.
