# src-tauri/src/edit/art/ready/graphics/mod.rs

The ready-made drawings. A change with `like` and one of their keys begins from it. They are data in eight files beside this one:

- `numbers.json`: big numbers, counters, progress and countdown.
- `charts.json`: one for every sort of chart but the lollipop.
- `diagrams.json`: timeline, steps, checklist, flow and others.
- `solids.json`: graphics with a stage, such as bars in a room, a podium or a trophy.
- `figures.json`: name card, speech bubble, drawn arrow, a figure that waves and others.
- `interface.json`: things people do on a screen, without a recording: a request that is typed and answered, things picked up by a pointer, a switch, a button that calls, a word pulled larger, settings, notices, a page that builds itself, a search, a calendar, a wall of apps, a conversation, a board with several people, lines of code, dictation.
- `film.json`: moments of a film: tiles one after the other with a flying camera, cards on a wheel, forms that circle around a name in depth, a promise on a cloud of colour, a round shape that stays while the world around it changes, a day over a town, rows of one word, dots that gather into a disc.
- `essay.json`: what a filmed essay needs: the questions, a chapter, a year, the meaning of a word, an article under a felt pen, a photo with a note, a road from station to station, headlines, then and now, a drive, letters in columns.

Each entry is a complete `Art` as JSON. Its `group` is the name of its file.

## Graphic

```rust
pub struct Graphic {
    pub key: String,
    pub name: String,
    pub group: String,
    pub say: String,
    #[serde(default)]
    pub when: String,
    pub secs: f32,
    #[serde(default)]
    pub playful: bool,
    pub art: Value,
}
```

`say` tells what it looks like and `when` what it is good for, both read by the AI. `secs` is how long it should be on. `playful` marks figures and party things made of shapes: people may pick them, the AI leaves them alone unless the user asks for a drawn look. `art` is read only when it is used, through `patched`, so it may leave out whatever has a default.

## graphics

```rust
pub fn graphics() -> &'static [Graphic]
```

All of them, numbers, charts, diagrams, figures, interface, film, essay, solids. It panics if a bundled file cannot be read.

## ready

```rust
pub fn ready(key: &str) -> Option<&'static Graphic>
```

One by its key.
