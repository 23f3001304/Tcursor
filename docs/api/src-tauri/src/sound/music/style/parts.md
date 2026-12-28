# src-tauri/src/sound/music/style/parts.rs

Small helpers that keep the styles short.

## choir

```rust
pub const fn choir(voices: usize, low: i32, high: i32) -> Choir
```

A choir.

## NONE

```rust
pub const NONE: [&str; 3] = ["", "", ""];
```

No rhythm at all.

## layer

```rust
pub const fn layer(group: Group, voice: Voice, role: Role, choir: Choir, steps: [&'static str; 3]) -> Layer
```

A player with the usual values.

## Layer::when

```rust
pub const fn when(mut self, from: f32, to: f32) -> Self
```

Between which energies it plays.

## Layer::at

```rust
pub const fn at(mut self, db: f32, pan: f32) -> Self
```

How loud it is and where it stands.

## beat

```rust
pub const fn beat(drum: Drum, from: f32, (db, pan): (f32, f32), steps: [&'static str; 3]) -> Beat
```

A drum.

## strip

```rust
pub const fn strip(db: f32, way: f32, room: f32, echo: f32, tint: &'static [Shape]) -> Strip
```

A group in the mix.

## Strip::wide

```rust
pub const fn wide(mut self, by: f32) -> Self
```

Makes it wider.
