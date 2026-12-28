# src-tauri/src/make/engine/trellis.rs

TRELLIS.2 through `trellis-cli` of trellis.cpp (v0.8.1), at its smaller size of 512. An experiment.

## Trellis

```rust
pub struct Trellis
```

The program and the folder of its weights.

## Trellis::new

```rust
pub fn new(folder: &Path) -> Option<Box<dyn Engine>>
```

`None` when the program is not there.

## NEED

```rust
const NEED: Need
```

What it takes of the graphics card in MiB, measured. It puts one of its models after the other onto it. With less free it says so and does not start.

## stage

```rust
pub(super) fn stage(line: &str) -> Option<(u32, u32)>
```

"4/7" from a line that begins a stage.
