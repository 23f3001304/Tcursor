# src-tauri/src/export/looks/ink/mod.rs

The words and shapes of the looks: the letters, the pen that draws them, and the story and drawing of every look of the groups `words` and `business` and of `pop-word`.

How the parts fit together: `letters` finds the outline of every letter, shapes the scripts that need it and sets words into lines, `atlas` turns the outlines into a picture of distances and emoji into a picture with their colours, `pen` writes one `Quad` per letter or shape, and `shaders/ink.wgsl` draws the quads on a sheet with a clear background. `kit` holds what several looks share. `words` and `business` hold the looks themselves, and `free` is the free text whose look comes from a recipe.

Everything is measured in page units: the short side of the video is always 1080 of them, so a look is written once and is right at every size.

## art

The graphics. See `art/mod.md`.

## LOOKS

```rust
pub const LOOKS: &[Gear] = ..;
```

One `Gear` for each look: the story that moves the window, the shader section that shows the sheet, how long its beginning and its end are, and the function that draws the words.

The numbers in `time(long, come, go)` are the seconds of the design board. In a longer block only the part between `come` and `go` is stretched.

`free-text` uses the shader section `text`, and `graphic` uses `business`.

### Behaviors

- `every_look_of_these_groups_has_its_drawing` - 28 looks, and only `slide` has no words.

## words

```rust
const fn words(key: &'static str, tell: Tell, come: f32, write: Write) -> Gear
```

The gear of a look of the group `words`, with what nearly all of them share: a story of `LONG` seconds, an end at 4.3 s and the shader section `business`, which blurs and darkens the picture behind the words.
