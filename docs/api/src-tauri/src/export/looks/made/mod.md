# src-tauri/src/export/looks/made/mod.rs

Written effects: effects that are given as formulas (`edit::made::Made`) and turned into shaders. An effect has one or more parts, drawn one after the other. A `pixels` part is a pass over every pixel. A `sheets` part is a set of flat meshes whose corners are placed by formulas, as shapes in space.

`code/` writes the WGSL for one part: its formulas as functions plus constants that say which of them exist, followed by the fixed shader (`pixels.wgsl` or `sheets.wgsl`). `values.rs` fills the numbers that code reads, once per frame. Only the formulas decide the shader, so moving a slider changes numbers and never compiles a new one.

## MADE

```rust
pub const MADE: &str = "made";
```

The section name of written effects, for pixel passes and for sheets.

## GLASS

```rust
pub const GLASS: &str = "made glass";
```

The mesh name for sheets that are seen through and therefore drawn in their own order.

## Drawn

```rust
pub struct Drawn {
    pub own: Arc<Own>,
    pub sheets: Option<[u32; 2]>,
    pub of: Of,
    pub words: bool,
    pub asks: bool,
    pub glass: bool,
    frame: Vec<Option<Formula>>,
}
```

One part ready to draw. `sheets` is the corners per sheet and the number of sheets, `None` for pixels. `of` is what lies on the sheets, `words` says it shows the letters of its text, `asks` that it looks at them (`Part::asks_for_words`), and `frame` holds the formulas worked out once per frame.

## AllDrawn

```rust
pub type AllDrawn = Arc<Vec<Drawn>>;
```

All parts of one effect, shared.

## key

```rust
fn key(m: &Made) -> String
```

What the cache knows an effect by: where it is, its knob keys, whether it has a word, and its parts. It must hold everything the generated code depends on.

## drawn

```rust
pub fn drawn(m: &Made) -> AllDrawn
```

The parts of an effect, built once and then kept (64 effects at most, then all are forgotten). If any part has a formula that makes no sense, the list is empty.

## reads_window

```rust
pub fn reads_window(own: &Own) -> bool
```

Whether the sheets of this code carry the window or a still, so the plan has to make the window picture. It looks for the `OF` constant in the code.

## one

```rust
fn one(m: &Made, nth: usize) -> Option<Drawn>
```

Builds part `nth`. Sheets that show words are always glass.

## reads_stills

```rust
pub fn reads_stills(own: &Own) -> bool
```

Whether pixels of this effect show moments of the recording, so that these have to be decoded for it.
## letters

The word of an effect. See `letters.md`.
