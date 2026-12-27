# src-tauri/src/export/preview/look_stills/card.rs

What one card of the effects list shows, from its key.

## Of

```rust
pub(crate) enum Of { Entry(&'static Entry), Own(Box<Look>) }
```

A catalogue look, or a look already built around a ready-made effect or text.

## Card

```rust
pub(crate) struct Card { pub of: Of, pub secs: f32, pub best: f32, pub click: bool }
```

`secs` is how long the look runs, `best` the moment in seconds that the still shows, `click` whether to make up a click at its start.

## card

```rust
pub(crate) fn card(key: &str) -> Option<Card>
```

Keys:

- a catalogue key (blur looks give `None`);
- `made/<key>`: a ready-made effect, on a free text if it works on letters;
- `free-text/<kind>/<key>` with kind `text`, `style`, `motion` or `texture`: a free text showing that recipe, with the recipe's name as its words. A motion is shown while it comes in, a text where its recipe says it is `best`, the others at the middle.

Anything else gives `None`.

## two_lines

Breaks a long name in two at the gap nearest to its middle, so that its letters are large enough to be seen on a card.
