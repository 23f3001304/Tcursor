# src-tauri/src/edit/made/patch.rs

Lays a change over a written effect.

## patched

```rust
pub fn patched(made: &Made, with: &Value) -> Result<Made, String>
```

The effect with the change applied, checked and brought into bounds. It never changes the input.

1. `with` must be an object. A key that means nothing is refused with the keys allowed there (compared with `full.json`, an example that has every key).
2. A non-empty `like` that differs from `made.like` replaces the whole base with that ready-made effect. An unknown key is an error.
3. The change is laid over it: objects merge, `null` removes a value so the default returns, lists replace.
4. `check` reads all formulas, then `tidy` clamps the numbers. When the result does not parse, the message names the key at fault.
