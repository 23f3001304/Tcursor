# src-tauri/src/export/looks/ink/art/stage/cast/skin.rs

## stuff

```rust
pub fn stuff(s: Stuff, mut k: Skin) -> Skin
```

Sets how rough, how metallic and how lacquered a skin is. `glass` also lets 62% of the light through, and `glow` shines by itself.

`screen` is glossy and shows its colours in any light.

A run of tones with `at` is one colour here too. `paper`, `stone` and `brushed` also have a grain.

## tone

```rust
pub fn tone(l: &Live, fill: Option<&Fill>, usual: &str) -> ([f32; 3], f32)
```

The first colour of a fill, or the usual one. Grey when it is unknown.

## skin

```rust
pub fn skin(p: &Part, l: &Live) -> Skin
```

The skin of a part: `fill`, else for words and icons `ink`, else the `line` colour, else `accent`. `glow` of the part adds light. Without `stuff` it is matte.
