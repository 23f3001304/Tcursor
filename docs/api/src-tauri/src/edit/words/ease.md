# src-tauri/src/edit/words/ease.rs

The curves of movements.

## Ease

```rust
pub enum Ease { Smooth, Even, In, Out, Snap, Over, Spring, Bounce, Ticks }
```

The curve of a movement. Also used for the ramps of a written effect. Names from other programs are read too: `linear`, `ease`, `soft`, `in_out`, `ease_in`, `ease_out`, `ease_in_out`, `back`. They are written as ours.
