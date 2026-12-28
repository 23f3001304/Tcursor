# src-tauri/src/sound/dsp/level/loud.rs

Loudness as broadcasters measure it (ITU-R BS.1770), which is close to what people hear. It agrees with ffmpeg's `ebur128` to a tenth of a decibel.

## heard

```rust
fn heard(x: &[f32]) -> Vec<f64>
```

The strength of each tenth of a second behind the filter that stands for the ear.

## lufs

```rust
fn lufs(mean: f64) -> f64
```

A mean square as LUFS.

## loudness

```rust
pub fn loudness(x: &Stereo) -> f32
```

The loudness of the whole. Quiet stretches do not count.

## of_parts

```rust
fn of_parts(parts: &[f64]) -> f32
```

The same from tenths of a second that were measured already.
