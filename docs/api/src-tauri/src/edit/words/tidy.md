# src-tauri/src/edit/words/tidy.rs

## tidy

```rust
pub fn tidy(w: Words) -> Words
```

Brings everything into bounds. Text is cut to `MAX_CHARS`, lists to their maxima, colours that are not `#rrggbb` are dropped (the ink falls back to `WHITE`), and non-finite numbers become the lower bound. Ranges include: size 0.01 to 1, weight 1 to 1000, spot position -0.5 to 1.5, pose distances within 40 letter heights, turns within 3600 degrees, a wave's `much` by what it moves, echo copies at most `MAX_ECHOES`, room 0 to the most of the other sizes, the shadow of a shape 0 to 1. Formulas are not touched.
