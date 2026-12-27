# src-tauri/src/export/looks/ink/letters/shape/elsewhere.rs

Stands in for `windows` on other systems: nothing is shaped, so letters stand one after the other.

## Unit

```rust
pub struct Unit {
    pub level: u8,
    pub breaks: bool,
}
```

The direction of a character and whether a line may break in front of it.

## Cluster

```rust
pub struct Cluster {
    pub on: Range<usize>,
    pub glyphs: Vec<(u16, [f32; 2])>,
    pub wide: f32,
}
```

Glyphs that belong together.

## goes_with

```rust
pub fn goes_with(&self, other: &Unit) -> bool
```

Whether two characters can be shaped together.

## analyse

```rust
pub fn analyse(_: &[u16], _: bool) -> Option<Vec<Unit>>
```

Always `None`.

## shape

```rust
pub fn shape(_: usize, _: &[u16], _: &Unit, _: bool) -> Option<Vec<Cluster>>
```

Always `None`.
