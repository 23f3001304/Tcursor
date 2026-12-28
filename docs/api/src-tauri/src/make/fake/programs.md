# src-tauri/src/make/fake/programs.rs

Programs that take the same options and say the same lines as the real ones.

## ball

```rust
pub fn ball(w: usize, h: usize, seed: u32) -> Pixels
```

A red ring on a light grey ground, what the fake painter answers.

## said

```rust
pub fn said(line: &str)
```

Writes to the output at once.

## options

```rust
pub fn options(args: &[String], pairs: &[&str], flags: &[&str]) -> Vec<(String, String)>
```

Reads the options and fails on one that the real program does not have.

## sd

```rust
pub fn sd(args: &[String])
```

The fake painter. The words FAIL, SLOW and NOMEM make it fail, wait, or run out of memory once.

## vision

```rust
pub fn vision(args: &[String])
```

The fake cutter. What it cuts out is blue, so that a test can tell it.

## audio

```rust
pub fn audio(args: &[String])
```

Hums each request, as audio.cpp would speak it, and looks whether it was asked rightly.

## triangle

```rust
pub fn triangle() -> Vec<u8>
```

The smallest GLB.

## trellis

```rust
pub fn trellis(args: &[String])
```

The fake sculptor. It wants a picture that is cut out.
