# src-tauri/src/make/split.rs

Takes a photograph apart: what stands in front, cut out, and the place behind it as it looks without it. A graphic lays the two on each other and moves them at different speeds.

## NO_CUTTER

```rust
const NO_CUTTER: &str
```

Said when the cutter is not on this computer. The cutting is always done here, also with a service chosen for painting.

## NO_FRONT

```rust
const NO_FRONT: &str
```

Said when nothing, or everything, was cut out.

## OPEN

```rust
const OPEN: &str
```

Said for a picture that has holes already.

## MOST_NAME

```rust
const MOST_NAME: usize = 80
```

The most letters for what stands in front.

## Halves

```rust
pub struct Halves {
    pub front: Asset,
    pub back: Asset,
}
```

Both are as large as the picture, so they fit on each other at the same `x`, `y`, `w` and `h`.

## told

```rust
fn told(thing: &str) -> String
```

What the painter is asked: the same picture without the thing.

## split

```rust
pub fn split(
    b: &Bench,
    secrets: &dyn SecretPort,
    id: &str,
    thing: &str,
    w: &Watch,
) -> Result<Halves, String>
```

Cuts the thing out, has the place painted without it, takes from that only what the thing covered (`clean/heal.md`), and puts both on the shelf. One run at a time, like all making (`job::alone`).
