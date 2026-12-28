# src-tauri/src/export/looks/ink/art/stage/body/mod.rs

The meshes that stand for a part, around the middle of its box with y up.

What each kind becomes: a filled box a block, a filled oval an ellipsoid, a filled path a pulled outline, a line or an outline without fill a tube, an icon tubes or a body, words letters with depth, a picture a card, and a `solid` its `shape`. Links and charts give nothing.

## figure

Models. See `figure.md`.

## letters

Words. See `letters.md`.

## lines

Tubes and pulled outlines. See `lines.md`.

## Bodies

```rust
pub type Bodies = Vec<(Arc<Mesh>, Place)>;
```

## THICK

```rust
const THICK: f32 = 14.0;
```

The width of a tube when `thick` is not set.

## usual

How deep a part is without `deep`: boxes, ovals and solids as their shorter side, words 0.22 of the letter size, pictures 3% of the shorter side and at least 2, the rest a fifth. An oval with `part` is a flat pie and also a fifth.

## hollow

```rust
pub fn hollow(p: &Part) -> bool
```

A part of which only the line is there: an icon that is not filled, or a box, oval or path with a `line` and no `fill`.

## thick

```rust
pub fn thick(p: &Part, l: &Live, flat: Option<f32>, size: [f32; 2]) -> f32
```

How deep a part is: what it says, else `flat`, else what fits its kind.

## Ask

```rust
pub struct Ask {
    pub deep: f32,
    pub drawn: f32,
    pub k: f32,
    pub shell: Option<f32>,
}
```

What the bodies of a part have to know: how deep it is, how much of its lines is there, how long one unit of the stage is in the scene, so that meshes are made at their size there, and how thick its wall is where it is hollow.

## bodies

```rust
pub fn bodies(p: &Part, l: &Live, places: &Places, ask: Ask) -> Bodies
```

An oval is a ball, but with `part` it is a pie and stays one when it is whole, so that nothing jumps at the end of its movement. With a `shell` a body gets a smaller one of the same shape left out of it.

## solid

The shape of a `solid` part. A round one is made as wide as deep and then pressed into its box. `thick` is the wall of a tube, the top of a cone and the body of a ring. A turned body keeps the size of its `points` and is centred on the box.

## dressed

```rust
pub fn dressed(skin: &mut Skin, p: &Part, image: &Image)
```

Puts a picture on a card. Without `stuff` it glows a little, so it shows its own colours in any light. Where it is see-through, the card is too.
