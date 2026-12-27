# src-tauri/src/edit/stand.rs

How the words of a ready-made look are moved, resized, turned, faded and lit. A free text has all of this in its own recipe (`words/place.md`, `words/ink.md`).

## Stand

```rust
pub struct Stand { pub at: [f32; 2], pub size: f32, pub turn: f32, pub alpha: f32, pub light: f32, pub dark: Option<f32>, pub soft: Option<f32> }
```

`at` is how far they are from their usual place, in parts of the picture; `turn` is in degrees; `size`, `alpha` and `light` are 1 as usual. `dark` and `soft` (0 to 1) say what the picture behind them does. Without them it does what the look wants, which `catalog.json` tells as `behind`. Only what was changed is written to `edit.json`.

## can_stand

```rust
pub fn can_stand(look: &str) -> bool
```

Whether a look has words that can be moved this way: every look of the place `words` except the free text.

## Stand::is_usual

```rust
pub fn is_usual(&self) -> bool
```

Nothing was changed. Such a `stand` is not kept.

## Stand::tidy

```rust
fn tidy(self) -> Stand
```

Brings every number into its range; what is no number becomes the usual value.

## stood

```rust
pub fn stood(now: &Stand, with: &Value) -> Result<Stand, String>
```

Lays a change over it. A key that is `null` goes back to its usual value; a key it does not know is an error that names the key, which the AI reads.
