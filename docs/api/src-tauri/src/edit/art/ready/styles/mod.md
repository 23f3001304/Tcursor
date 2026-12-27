# src-tauri/src/edit/art/ready/styles/mod.rs

The sets of colours of graphics, from `styles.json` beside this file: `night`, `day`, `keynote`, `paper`, `newsroom`, `swiss`, `terminal`, `blueprint`, `broadcast` and `clay`.

Every style has the same names, so a drawing can change its style without losing a colour: `ground`, `card`, `line`, `ink`, `quiet`, `rest`, `accent`, `second`, `third`, `fourth`, `good` and `bad`. The test `every_style_has_all_colours` holds this.

- `ground` is for a flat ground, `card` for surfaces, `line` for edges and grid lines.
- `ink` is for words, `quiet` for words that matter less, `rest` for marks that step back.
- `accent` to `fourth` are the colours of things in a chart, `good` and `bad` say what they mean.

## FIRST

```rust
pub const FIRST: &str = "night";
```

The style of a drawing that names none.

## Style

```rust
pub struct Style { pub key: String, pub name: String, pub say: String, pub font: String, pub tones: BTreeMap<String, String> }
```

`say` is read by the AI. `font` is used where neither the part nor the drawing names one.

## styles

All of them, in the order of the file.

## style

```rust
pub fn style(key: &str) -> Option<&'static Style>
```
