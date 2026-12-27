# src-tauri/src/edit/ops/free.rs

Turns a text block of an older video into a free text (`EditOp::TextToFree`).

## text_to_free

```rust
pub fn text_to_free(doc: &mut EditDoc, id: &str, tone: Option<String>)
```

Removes the text item and adds a `free-text` look with the same times at the same place, on a free row of the effects track. An unknown id changes nothing.

- The words lose `*`, `{` and `}`; the second line becomes a starred line in the accent size, weight 500.
- Size, side, offset and the way it comes and goes are carried over.
- `plate` stays a black plate, `accent` keeps its letters in the accent colour, and `bar` keeps its line beside the text. Whether the letters have a shadow is carried over too.
- `tone` is the accent colour of the settings, which the document does not know. The editor sends it; without it the colour the app begins with is used.

The position is found by measuring the new text, so that it keeps its distance to the edges.
