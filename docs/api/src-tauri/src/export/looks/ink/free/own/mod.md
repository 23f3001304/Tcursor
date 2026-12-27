# src-tauri/src/export/looks/ink/free/own/mod.rs

The shader code a text needs for its own formulas: textures of the letters (`stuff.rs`, part of the ink shader) and bending and air (`air.rs`, part of the pass `text`). A recipe without formulas uses the plain shaders.

## KEPT

```rust
const KEPT: usize = 64;
```

How many texts keep their code.

## accent

```rust
fn accent(w: &Words) -> Option<&Stuff>
```

The texture of the accent words, if they have one of their own.

## which

```rust
pub fn which(w: &Words, is_accent: bool) -> f32
```

The texture a letter has, as `ink-own.wgsl` counts: 0 none, 1 the text's, 2 the accent's.

## stuff_of

```rust
pub fn stuff_of(w: &Words, is_accent: bool) -> &Stuff
```

The texture settings that apply to a letter.

## key

```rust
fn key(w: &Words) -> String
```

What the code cache knows a text by: its textures, warp and air settings.

## own

```rust
pub fn own(w: &Words) -> Option<Arc<Own>>
```

The code of a text, made once. `None` when it has no formulas.
