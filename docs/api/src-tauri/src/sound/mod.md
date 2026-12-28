# src-tauri/src/sound/mod.rs

The sound that TCursor makes itself: effects and music, computed from nothing. There are no samples and no downloads, and the same wish always gives the same sound, sample for sample. `dsp` holds the tools, `effects` the 28 single sounds, `music` whole pieces, `film` everything on the clock of a finished film, and `catalog` the list that the editor and the AI choose from.

## RATE

```rust
pub const RATE: u32 = 48_000;
```

Samples a second, for every sound that is made.

## SR

```rust
pub const SR: f32 = RATE as f32;
```

The same number for sums.
