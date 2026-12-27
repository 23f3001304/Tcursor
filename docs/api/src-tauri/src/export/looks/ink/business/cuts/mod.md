# src-tauri/src/export/looks/ink/business/cuts/mod.rs

The change-overs `slide`, `brand-wipe` and `before-and-after`. The shader sections draw them; here are their stories and words.

## slide

```rust
pub fn slide(n: &Now) -> State
```

Both clips slide by. There are no words.

## wipe

```rust
pub fn wipe(n: &Now) -> State
```

How far the panels have come.

## wipe_ink

```rust
pub fn wipe_ink(pen: &mut Pen, n: &Now, st: &State)
```

The name while the panels cover the picture.

## halves

```rust
pub fn halves(n: &Now) -> State
```

Where the line between the two takes stands: 1 shows only the first, 0 only the second.

## halves_ink

```rust
pub fn halves_ink(pen: &mut Pen, n: &Now, st: &State)
```

The names of the two takes. Each lies on its own take: the line covers it and lets it go again.
