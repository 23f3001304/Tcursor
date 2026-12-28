# src-tauri/src/shoot/hand/rhythm.rs

The rhythm of typing and scrolling.

## PER_SEC

```rust
const PER_SEC: f32 = 60.0;
```

Pictures in a second.

## letters

```rust
pub fn letters(text: &str, seed: &str) -> Vec<f32>
```

How long to wait before each letter, with a breath after words and signs.

## scroll

```rust
pub fn scroll(far: f32) -> Vec<f32>
```

How far the wheel turns in each picture to get to a place softly.
