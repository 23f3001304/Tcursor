# src-tauri/src/export/preview/look_stills/card.rs

What one card of the effects list shows, from its key.

## Of

```rust
pub(crate) enum Of { Entry(&'static Entry), Own(Box<Look>) }
```

A catalogue look, or a look already built around a ready-made effect or text.

## Card

```rust
pub(crate) struct Card { pub of: Of, pub secs: f32, pub best: f32, pub click: bool, pub moves: bool }
```

`secs` is how long the look runs, `best` the moment in seconds that the still shows, `click` whether to make up a click at its start, `moves` whether the camera is on its way while the still is taken: an effect that shows what was there before needs that.

## ASSET_SECS

How long the card of an asset runs.

## drawn

The card of a graphic that begins `like` a key or an id, in another style if one is said.

## card

```rust
pub(crate) fn card(key: &str) -> Option<Card>
```

Keys:

- a catalogue key (blur looks give `None`);
- `made/<key>`: a ready-made effect, on a free text if it works on letters;
- `free-text/<kind>/<key>` with kind `text`, `style`, `motion` or `texture`: a free text showing that recipe, with the recipe's name as its words. A motion is shown while it comes in, a text where its recipe says it is `best`, the others at the middle;
- `graphic/<key>` and `graphic/<key>/<style>`: a ready-made graphic, in its own or in that style, shown for its own `secs`, the still at 62% of them;
- `asset/<id>`: something from the shelf, shown the same way for `ASSET_SECS`.

Anything else gives `None`.

## two_lines

Breaks a long name in two at the gap nearest to its middle, so that its letters are large enough to be seen on a card.
