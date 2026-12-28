# src-tauri/src/make/voice/ready.rs

Sound of any kind made into what a narration is: one channel, 48 kHz, no silence around it, and always as loud.

## LOUD

```rust
pub const LOUD: f32 = -16.0;
```

How loud a narration is, in LUFS.

## MOST_DB

```rust
const MOST_DB: f32 = -1.5;
```

The highest peak.

## LEAD

```rust
const LEAD: u32 = 30;
```

What stays of the silence before the first sound, in ms.

## TAIL

```rust
const TAIL: u32 = 80;
```

What stays of the silence after the last sound, in ms.

## FADE

```rust
const FADE: u32 = 8;
```

How long both ends fade, in ms.

## samples

```rust
pub fn samples(ms: u32) -> usize
```

Samples of so many ms.

## ms

```rust
pub fn ms(samples: usize) -> u32
```

Ms of so many samples.

## read

```rust
pub fn read(file: &[u8], pace: f32) -> Result<Vec<f32>, String>
```

Any sound file through ffmpeg, faster or slower at the same pitch when the voice cannot do that itself.

## kept

```rust
pub fn kept(path: &Path) -> Result<Vec<f32>, String>
```

A sentence that is kept.

## write

```rust
pub fn write(x: &[f32], path: &Path) -> Result<(), String>
```

Writes a file, all of it or nothing.

## trimmed

```rust
pub fn trimmed(x: &[f32]) -> (Vec<f32>, u32)
```

Without the silence around it, and how much went at the beginning.

## levelled

```rust
pub fn levelled(x: Vec<f32>) -> Vec<f32>
```

At `LOUD`, with the peaks held back.
