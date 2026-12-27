# src-tauri/src/export/looks/ink/pen/mod.rs

A small drawing kit that works like a canvas, but writes quads for the graphics card. `Quad`, `Atlas`, `Page`, `Ink`, `Pen::new` and `Pen::done` are what the renderer knows; the looks use the rest.

`turn.rs` holds the transforms and `own.rs` the shader code of one text. `shaders/ink.wgsl` draws every quad as two triangles (`draw(0..6, 0..quads)`), adds a shape on top of the last one and writes colours that already hold their opacity.

## Quad

```rust
pub struct Quad(pub [[f32; 4]; 13]);
```

One letter, box, ring, line or triangle as thirteen vec4, in the order of `struct Q` in `ink.wgsl`: the transform, the kind, the box, the place in the atlas, the edge, four colours, their opacities and places, the line of the gradient, the clip, the perspective parts of the transform and of the clip, and the two parts of a texture.

## Pictures

```rust
pub struct Pictures {
    pub size: (u32, u32),
    pub data: Vec<u8>,
}
```

Emoji with their colours: RGBA, the opacity already in the colours. Empty when there are none.

## Atlas

```rust
pub struct Atlas {
    pub id: u32,
    pub size: (u32, u32),
    pub data: Vec<u8>,
    pub pictures: Pictures,
}
```

The letters as distances, and the emoji among them in colour. Two atlases with one `id` are the same.

## bytes

```rust
pub fn bytes(&self) -> usize
```

How much room the atlas takes.

## Page

```rust
pub struct Page {
    pub size: [f32; 2],
    pub k: f32,
    // From window units to the page, for what points at something in the window.
    pub on_window: Mat,
}
```

The sheet: its size in page units, how many pixels one unit is, and the way from the window's units to the page.

## of

```rust
pub fn of(out: [f32; 2], on_window: Mat) -> Page
```

The page of a video of this size. `on_window` must already lead to page units, not to pixels.

## Ink

```rust
pub struct Ink {
    pub quads: Vec<Quad>,
    pub atlas: Arc<Atlas>,
    pub own: Option<Arc<Own>>,
}
```

What the renderer gets: the quads, their atlas and the text's own shader code.

## Clip

```rust
pub struct Clip {
    pub to: Turn,
    pub half: [f32; 2],
    pub round: f32,
}
```

Only what lies in this rounded box is drawn. The box may be turned on its own.

## Clip::of

```rust
pub fn of(at: &Turn, [x0, y0, x1, y1]: [f32; 4], round: f32) -> Clip
```

A clip to the box given in the place `at`.

## OPEN

```rust
const OPEN: Clip = ..;
```

The clip that cuts nothing.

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
    quads: Vec<Quad>,
    letters: Vec<(u32, Key)>,
    cells: HashMap<Key, Cell>,
}
```

Draws. `at`, `alpha` and `clip` are the current place, opacity and clip, `emoji` says how emoji are filled, `dust` how far letters are eaten away (0 to 1), and `stuff` with `own` the texture of the letters and its code. `far` is how far from the edge of a letter something will be drawn, in ems, so large letters can be kept with that much surroundings; 0 is right for drawing close to the edge. They may be changed directly.

## new

```rust
pub fn new(page: Page) -> Pen
```

A pen for an empty page.

## done

```rust
pub fn done(mut self) -> Ink
```

The finished drawing. Letters get their place in the atlas here, when all of them are known. An empty drawing has the atlas 0 of one texel.

## apart

```rust
pub fn apart(&mut self, draw: impl FnOnce(&mut Pen))
```

Draws with its own place, opacity, clip, way of emoji, dust and texture. They are as before when it is done.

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

## Pen::quad

```rust
fn quad(&mut self, kind: f32, at: [f32; 4], more: [f32; 4], round: f32, e: Edge, p: Paint)
```

Writes one quad with the current place, opacity, clip and texture. Nothing is written when it could not be seen.
