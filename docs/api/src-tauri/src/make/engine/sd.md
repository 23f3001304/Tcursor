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

## BESIDE

```rust
const BESIDE: u32 = 550;
```

What the program takes besides what it is told to keep to, in MiB.

## LEAST

```rust
const LEAST: f32 = 1450.0;
```

The least it needs for the smallest picture. Like the two below measured with this model.

## PER_MILLION

```rust
const PER_MILLION: f32 = 660.0;
```

What each million pixels adds.

## PER_LIKE

```rust
const PER_LIKE: f32 = 250.0;
```

What each picture to go by adds.

## MOST

```rust
const MOST: f32 = 2.2;
```

How many times the least is still of use. More does not make it faster.

## SIDE

```rust
const SIDE: u32 = 16;
```

Sides are a whole number of these.

## need

```rust
fn need([w, h]: [u32; 2], likes: usize) -> Need
```

What a picture takes of the graphics card. One of 1024 by 1024 works with 2.7 GB, one of 1920 by 1088 with 3.4 GB.

## smaller

```rust
fn smaller([w, h]: [u32; 2]) -> Option<[u32; 2]>
```

The next smaller size, for a card with too little free. `None` below half a million pixels.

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
fn command(&self, o: &Order, [w, h]: [u32; 2], out: &Path, most: Option<u32>) -> std::io::Result<Command>
```

The call with all options. The words go through a file, so that no letter gets lost on the way. `most` is how much of the card it may take in MiB: it is always told, because the program fills the card otherwise.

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
