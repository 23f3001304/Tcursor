# src-tauri/src/objects/engine/ort/numbers.rs

The kinds of numbers that models use, and the way between them and `f32`.

## Of

```rust
pub enum Of { Float = 1, Int = 6, Long = 7, Bool = 9 }
```

The kinds that are supported, with the numbers the library uses for them.

## Of::read

```rust
pub fn read(n: c_int) -> Option<Of>
```

The kind for a number of the library.

## Of::bytes

```rust
pub fn bytes(self, all: &[f32]) -> Vec<u8>
```

`f32` written as this kind.

## Of::numbers

```rust
pub unsafe fn numbers(self, at: *const u8, n: usize) -> Vec<f32>
```

This kind read as `f32`.
