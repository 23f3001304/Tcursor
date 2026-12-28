# src-tauri/src/edit/made/tidy.rs

Brings every number of an effect into its bounds. Formulas are not touched, `check` has read them.

## MOST_PAST

The furthest an effect may look back, 3 seconds.

## CHOICES

The most names of one choice, 8. A slider with names always goes from 0 to the number of the last one.

## tidy

```rust
pub fn tidy(m: Made) -> Made
```

- `name` and knob names at most 40 characters, `say` 160. A blank knob name becomes its key.
- Knobs: at most `MAX_KNOBS`, `from` and `to` within -1000 to 1000, `to` forced to `from + 1` if not above `from`, `at` between them.
- `tones`: only valid `#rrggbb`, at most `MAX_TONES`.
- `come`, `go` 0 to 20 s; `fps` 0 to 60; at most `MAX_PASSES` parts.
- `word`: see `word.md`.
- Sheets: `many` 1 to `MOST_SHEETS`, cells 1 to 240 by 1 to 120, then cells are shrunk until all sheets together have at most `MOST_CELLS`. `eye` 5 to 110.
