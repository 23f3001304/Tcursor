# src-tauri/src/export/looks/ink/art/stage/body/lines.rs

## closed

The edges of an outline, back to its start.

## pulled

```rust
pub fn pulled(lines: &[Vec<P2>], mid: P2, k: f32, deep: f32, round: f32) -> Bodies
```

Filled outlines as one body of thickness `deep`.

## tip

An arrow head or a dot at the end of a tube.

## tubes

```rust
pub fn tubes(lines: &[Vec<P2>], mid: P2, k: f32, thick: f32, draw: f32, ring: bool, tips: [Tip; 2]) -> Bodies
```

Lines as round tubes, `draw` of their length, 0 to 1. A whole line that returns to its start, or that `ring` says is closed, has no ends.

## icon_of

```rust
pub fn icon_of(name: &str, [w, h]: [f32; 2], thick: f32, deep: f32, draw: f32) -> Bodies
```

An icon in a box: tubes for its lines, or bodies for a filled one.

## part

```rust
pub fn part(p: &Part, l: &Live, size: [f32; 2], deep: f32, draw: f32) -> Bodies
```

An `icon` part. `row` takes the icon of the copy's row. Without `thick` the tubes are a ninth of the width.
