# src-tauri/src/export/looks/made/code/pixels.rs

The code of a `pixels` part.

## pixels

```rust
pub fn pixels(m: &Made, nth: usize, p: &Pixels, read: &ReadPart) -> String
```

The key functions with their defaults, constants (`BEYOND` for what lies past the edge, `TWO`, `WORDS`, `OWN_INK`, `SPLIT`, `SOFT`, `HIGH`) and `pixels.wgsl`. Only the first part of a change-over has both clips. `OWN_INK` is set when a text effect asks for the ink itself and so decides where it shows. What `word(…)` reads comes from `words.wgsl` (the words of the text the effect is on) or `letters.wgsl` (the word the effect has). `ink.wgsl` follows for formulas that look at the letters around a place.

`asks.wgsl` holds what a formula can ask besides the colour at a place: thresholds, tones, edges, sorted runs and earlier pictures. The flags `AGO`, `STILL`, `DAUB`, `CLEAN` and `WAS` say which of these the part uses, so that the others cost nothing.
