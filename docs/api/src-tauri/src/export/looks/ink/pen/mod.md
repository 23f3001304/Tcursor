# src-tauri/src/export/looks/ink/pen/mod.rs

A small drawing kit that works like a canvas, but writes quads for the graphics card. `Quad`, `Atlas`, `Page` (`page.md`), `Ink`, `Pen::new` and `Pen::done` are what the renderer knows; the looks use the rest.

`turn.rs` holds the transforms, `own.rs` the shader code of one text, `page.rs` the page and the clip, and `drawn.rs` pictures and free shapes. `shaders/ink.wgsl` draws every quad as two triangles (`draw(0..6, 0..quads)`), adds a shape on top of the last one and writes colours that already hold their opacity.

## drawn

Pictures and free shapes. See `drawn.md`.

## page

`Page`, `Clip` and `OPEN`, the first two also named here. See `page.md`.

## Edge

```rust
pub struct Edge {
    pub outer: f32,
    pub inner: f32,
    pub soft: f32,
}
```

Which part of a shape is filled: from `inner` to `outer` units outside of its edge, softened by `soft`. This one struct makes a filled letter, an outline and a shadow.

## FILL

```rust
pub const FILL: Edge = ..;
```

The whole shape.

## line

```rust
pub fn line(wide: f32) -> Edge
```

A line of this width along the edge.

## soft

```rust
pub fn soft(by: f32) -> Edge
```

A soft shape, for shadows. `by` is the spread of the blur.

## Pen

```rust
pub struct Pen {
    pub page: Page,
    pub at: Turn,
    pub alpha: f32,
    pub clip: Option<Clip>,
    pub emoji: Emoji,
    pub dust: f32,
    pub far: f32,
    pub stuff: [[f32; 4]; 2],
    pub own: Option<Arc<Own>>,
    pub mark: u32,
    pub again: Option<usize>,
    pub scouts: bool,
    pub seen: HashMap<u32, [f32; 4]>,
    pub drawn: HashMap<u32, (Window, [usize; 2])>,
    quads: Vec<Quad>,
    marks: Vec<u32>,
    letters: Vec<(u32, Key)>,
    cells: HashMap<Key, Cell>,
}
```

Draws. `at`, `alpha` and `clip` are the current place, opacity and clip, `emoji` says how emoji are filled, `dust` how far letters are eaten away (0 to 1), and `stuff` with `own` the texture of the letters and its code. `far` is how far from the edge of a letter something will be drawn, in ems, so large letters can be kept with that much surroundings; 0 is right for drawing close to the edge. They may be changed directly.

A page that moves is drawn twice: `again` is where the second time begins, and `mark` whom the next quads belong to. Pictures that are slow to draw must be the same both times: a pen that `scouts` only finds out what is `seen` of them at either time, in parts of their box, and `drawn` keeps which pixels were made.

## scout

```rust
pub fn scout(&self) -> Pen
```

An empty page that stands as this one does, to find out what will be seen on it.

## new

```rust
pub fn new(page: Page) -> Pen
```

A pen for an empty page.

## apart

```rust
pub fn apart(&mut self, draw: impl FnOnce(&mut Pen))
```

Draws with its own place, opacity, clip, way of emoji, dust and texture. They are as before when it is done.

## Pen::many

```rust
pub fn many(&self) -> usize
```

How many quads are written so far.

## Pen::once

```rust
pub fn once(&self) -> usize
```

The same for one of the two times that a moving page is drawn.

## Pen::belongs

```rust
pub fn belongs(&mut self, nth: usize, i: usize)
```

From here on everything belongs to part `nth` in its copy `i`, inside of whatever is being drawn.

## shift

```rust
pub fn shift(&mut self, x: f32, y: f32)
```

Moves what is drawn next.

## turn

```rust
pub fn turn(&mut self, a: f32)
```

Turns what is drawn next, in radians, clockwise on the screen.

## scale

```rust
pub fn scale(&mut self, x: f32, y: f32)
```

Scales what is drawn next.

## finer

```rust
pub fn finer(&mut self, k: f32)
```

From here on `k` units are what one was, and everything stays as large as it is. The pen keeps the unit of everything it draws (`Pen::unit`), which the motion blur needs.

## onto

```rust
pub fn onto(&self, [x, y]: [f32; 2]) -> [f32; 2]
```

Where a point of the current place lies on the page.

## within

```rust
pub fn within(&mut self, [x0, y0, x1, y1]: [f32; 4], round: f32)
```

From here on only what lies in this box is drawn. It takes the place of an earlier clip.

## also

```rust
pub fn also(&mut self, on: [f32; 4], round: f32) -> bool
```

From here on only what lies in this box too is drawn: the clip becomes what the two boxes share. Two boxes that lean against each other cannot both be kept. Then the earlier one stays and the answer is false.

## Pen::quad

```rust
fn quad(&mut self, kind: f32, at: [f32; 4], more: [f32; 4], round: f32, e: Edge, p: Paint)
```

Writes one quad with the current place, opacity, clip and texture. Nothing is written when it could not be seen.
