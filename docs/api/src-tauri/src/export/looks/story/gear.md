# src-tauri/src/export/looks/story/gear.rs

The description of how one look is drawn: its story, shaders, sizes and timing.

## Gear

```rust
pub struct Gear { pub key: &'static str, pub tell: Tell, pub long: f32, pub mid: (f32, f32), pub join: f32, pub fx: &'static str, pub mesh: &'static str, pub size: Size, pub dabs: &'static str, pub many: fn(&Opts) -> u32, pub loose: bool, pub behind: bool, pub fit: f32, pub ink: Option<Write>, pub shares: Shares }
```

`long` is the story length in seconds, `mid` where arrival ends and leaving starts, `join` how long it blends with the plain picture at both ends. `size` gives corners and instances of a shape, `many` the number of sprites, `fit` how much smaller the shape is inside another one.

## Shares

```rust
pub enum Shares { Nothing, Pass, Rest }
```

What several looks of the same key share when they are on together. Each of them changes everything except a part of its own, and one after the other they would leave no part alone. `Pass`: one pass draws all of them. `Rest`: the first pass changes what lies around all of the parts, and every look draws its own part.

## look

```rust
pub const fn look(key: &'static str, tell: Tell) -> Gear
```

A gear with defaults: a one second story, the plain shader and nothing else. The methods below change one thing each and are `const`, so tables stay constants.

## Gear::time

```rust
pub const fn time(self, long: f32, come: f32, go: f32) -> Gear
```

## Gear::loose

```rust
pub const fn loose(self) -> Gear
```

The window leaves its place, so clicks cannot stay pinned to it.

## Gear::behind

```rust
pub const fn behind(self) -> Gear
```

Drawn behind the window when the window is a shape of its own.

## Gear::fit

```rust
pub const fn fit(self, fit: f32) -> Gear
```

A shape inside another one has only the window to show it on. One that reaches over its edge gets smaller by this, so nothing of it is cut off.

## Gear::shares

```rust
pub const fn shares(self, shares: Shares) -> Gear
```

## Gear::ink

```rust
pub const fn ink(self, write: Write) -> Gear
```

Gives the look words or shapes to draw.
