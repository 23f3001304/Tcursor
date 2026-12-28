# src-tauri/src/make/engine/sd.rs

FLUX.2 klein 4B through `sd-cli` of stable-diffusion.cpp (release master-1352-400a530).

## STEPS

```rust
const STEPS: u32
```

The painting steps.

## PAINT

```rust
const PAINT: [f32; 2]
```

Where on the way the painting begins and ends.

## Sd

```rust
pub struct Sd
```

The program and the folder of its weights.

## Sd::new

```rust
pub fn new(folder: &Path) -> Option<Box<dyn Engine>>
```

`None` when the program is not there.

## Sd::command

```rust
fn command(&self, o: &Order, out: &Path, small: bool) -> std::io::Result<Command>
```

The call with all options. The words go through a file, so that no letter gets lost on the way.

## counted

```rust
pub(super) fn counted(line: &str) -> Option<(u32, u32)>
```

"2/4" from a progress bar.

## heard

```rust
pub(super) fn heard(line: &str, painted: &mut bool, w: &Watch)
```

Turns a bar into progress. Bars of `#` are weights being read, the bar with four steps is the painting, and what follows is the last step.
