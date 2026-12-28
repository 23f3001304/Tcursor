# src-tauri/src/objects/fake.rs

For tests: a recording with a red ball, and a stand-in for the model that finds things by their colour. It runs as a second program and speaks as the real one does.

## Place

```rust
pub struct Place(pub Bench, pub ProjectPaths, PathBuf)
```

A folder with a project and everything around it. It is deleted at the end of the test.

## Place::new

```rust
pub fn new(name: &str) -> Self
```

An empty place.

## Place::with

```rust
pub fn with(self, many: usize, at: impl Fn(usize) -> Option<(f32, f32)>) -> Option<Self>
```

With a recording of a ball. None when this computer has no ffmpeg.

## Place::drawn

```rust
pub fn drawn(self, many: usize, draw: impl Fn(usize) -> Vec<u8>) -> Option<Self>
```

With a recording of pictures that the test draws.

## ball

```rust
pub fn ball(at: Option<(f32, f32)>) -> Vec<u8>
```

One picture of the ball, with the grey stripes it moves over.

## thing

```rust
pub fn thing(at: (f32, f32), at_ms: u32, end_ms: u32) -> Object
```

An object that was pointed at with one click.

## ByColour

```rust
struct ByColour { ask: Ask, tone: Option<[u8; 3]> }
```

The stand-in.

## ByColour::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

A coarse mask of everything that has the colour that was pointed at. At two places it breaks, as a real one may.

## program_of_the_test

```rust
fn program_of_the_test(_: &Path, ask: &Ask) -> Result<Program, String>
```

Starts this test program as the stand-in.

## program

```rust
fn program()
```

Not a test: what runs in it.
