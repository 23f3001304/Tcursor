# src-tauri/src/export/looks/ink/pen/ink.rs

What the pen hands over to the renderer.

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

## Ink

```rust
pub struct Ink {
    pub quads: Vec<Quad>,
    pub shots: Vec<usize>,
    pub atlas: Arc<Atlas>,
    pub own: Option<Arc<Own>>,
}
```

What the renderer gets: the quads, where each picture of a movement ends among them (`shots.md`), their atlas and the text's own shader code.

## done

```rust
pub fn done(mut self) -> Ink
```

The finished drawing. Letters get their place in the atlas here, when all of them are known. An empty drawing has the atlas 0 of one texel.
