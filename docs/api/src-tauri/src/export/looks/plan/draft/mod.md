# src-tauri/src/export/looks/plan/draft/mod.rs

The plan while it is being built: helpers that add the steps of one look or of several that belong together.

## Draft

```rust
pub struct Draft { pub geo: Geo, pub all: Shared, pub page: Page, pub steps: Vec<Step>, pub marked: bool, pub panel: Option<Panel>, pub away: Vec<Part> }
```

`all` is what the looks say about the window in the finished picture. The steps for a shape get a `Shared` of their own. `away` is what has moved apart from the rest: an object, or the window without it.

## alone

```rust
fn alone(fx: &'static str) -> Draw
```

The pass of a shader section that stamps no dabs.

## Draft::add

```rust
fn add(&mut self, draw: Draw, mut u: U, role: Role)
```

Adds a step. Once a shape has been put in the window's place, every later step is told so.

## Draft::bare

```rust
pub fn bare(&mut self, draw: Draw, all: &Shared, role: Role)
```

Adds a step that belongs to no single look.

## Draft::mesh

```rust
pub fn mesh(&mut self, t: &Told, all: &Shared, role: Role)
```

Adds the shape of a look, if it has one.

## Draft::fx

```rust
pub fn fx(&mut self, t: &Told, all: &Shared, role: Role)
```

Adds the shader pass of a look. A plain gear with no sprites and no ink gets no pass. A written effect adds its parts here, unless it was already drawn as a shape.

## Draft::paint

```rust
fn paint(&mut self, t: &Told, u: U, role: Role)
```

The same with numbers that were changed before.

## Draft::made

```rust
fn made(&mut self, t: &Told, all: &Shared, role: Role)
```

Adds one step for each part of a written effect, in order: a mesh for sheets (`made glass` when seen through) or a pixel pass. A part that shows the letters or asks for them gets their picture (`Drawn.words`, `Drawn.asks`). Pixel parts are left out inside another shape. In a change-over only the first part gets both clips.

## Draft::write

```rust
fn write(&mut self, t: &Told, own: Option<&Words>)
```

Gives the last step the words and shapes of its look (`written.md`).

## Draft::on_window

```rust
pub fn on_window(&mut self, looks: &[&Told])
```

The looks on the window, one after the other. Looks of one key that `share` a pass (`Shares`) are found here: with `Shares::Pass` the lowest one draws all of them, with `Shares::Rest` it changes what lies around all of their parts and each draws its own part. More than `TOGETHER` of them start a new group. Looks of different keys share the dark (`dusk`): it gets as dark as the strongest wants it, and nobody darkens what another one keeps bright.

## Draft::hand

```rust
pub fn hand(&mut self, from: usize)
```

Gives the pointer to the last effect pass from step `from` on, or adds a plain pass for it.

## Panel

```rust
pub type Panel = ([f32; 4], f32, f32)
```

Where the webcam is: its box, its corner and how much of it shows.

## CARD

```rust
const CARD: &str = "lift"
```

The pass that takes a part off the window. Shapes go along with it.
