# src-tauri/src/edit/art/mod.rs

The data of a graphic: a chart, a diagram, a big number, a figure or any other drawing of one's own. A look with the key `graphic` carries one `Art` in `Look::art`. It is data only. The engine draws it in `export/looks/ink/art`.

**The sheet.** The parts lie on a sheet of `size` units with 0, 0 at the top left and y down, as in an SVG. The sheet is scaled into the picture, so the units are not pixels. The first part lies at the bottom.

**Numbers.** Most numbers of a part are a `Num` (`num.md`): fixed, a formula, or keys over time.

**Colours and tables.** `tones` gives names to colours and `data` to tables of rows, so that one change reaches every part that uses the name.

**Changing it.** Every change is a JSON object laid over an `Art` (`patch/mod.md`). The editor, the AI and the edit ops all go through that one function.

**What it uses.** A part can show something from the shelf (`shelf/mod.md`) by its id in `asset`.

## GRAPHIC

```rust
pub const GRAPHIC: &str = "graphic";
```

The catalogue key of the look that shows a drawing.

## MAX_SAY

```rust
pub const MAX_SAY: usize = 200;
```

The most characters of `say`. More are cut off.

## MAX_ALL

```rust
pub const MAX_ALL: usize = 1200;
```

The most parts, parts inside of parts counted too.

## MAX_DEEP

```rust
pub const MAX_DEEP: usize = 8;
```

The most levels of parts in each other. The top level is the first.

## MAX_LISTS

```rust
pub const MAX_LISTS: usize = 12;
```

The most tables in `data`.

## OF_ROW

```rust
pub const OF_ROW: &str = "row"
```

An icon, a colour or a picture that each row of the table brings.

## SIDES

```rust
pub const SIDES: (f32, f32) = (40.0, 8000.0);
```

The least and the most a side of the sheet may be, in units.

## usual

```rust
pub(crate) fn usual<T: Default + PartialEq>(v: &T) -> bool
```

Whether a value is its default. Such a value is not written to `edit.json`.

## Fit

```rust
pub enum Fit { Inside, Cover, Page }
```

`Inside` leaves room around the sheet: it takes at most 88% of the picture's width and 84% of its height. `Cover` makes the sheet fill the whole picture, and what does not fit is cut off. `Page` fills the picture without cutting anything off: the sheet takes the shape of the picture, with a shorter side of `SHORT` units, and formulas place their parts by `wide` and `high`. Written `inside`, `cover` and `page`.

## SHORT

```rust
pub const SHORT: f32 = 900.0;
```

The shorter side of a sheet that takes the shape of the picture.

## Art

```rust
pub struct Art { pub say: String, pub like: String, pub style: String, pub size: [f32; 2], pub fit: Fit, pub hold: Hold, pub font: String, pub tones: BTreeMap<String, String>, pub data: BTreeMap<String, Vec<Row>>, pub beats: BTreeMap<String, Num>, pub parts: Vec<Part>, pub behind: Behind, pub view: Vec<Stop>, pub blur: Option<f32>, pub come: Option<Move>, pub go: Option<Move> }
```

- `say`: what it shows, in a few words. It is the name of the block on the timeline.
- `like`: the key of the ready-made graphic or the id of the asset it began with, else empty.
- `style`: a set of colours (`ready/styles/mod.md`). Empty counts as `night`.
- `size`: the sheet, `[1600, 900]` by default.
- `hold`: `picture` stands still over the video, `window` lies on the recorded window and moves with it.
- `font`: `rounded`, `classic`, `typewriter` or `poster`. Empty takes the font of the style.
- `tones`: names for colours, each `#rgb` or `#rrggbb`. A name here wins over the same name of the style.
- `beats`: numbers with a name that every formula of the drawing knows, at most `MAX_BEATS`. Led by keys they tell its story: all parts that follow one move together. One may build on others.
- `behind`: what happens to the video behind it: darkened, blurred, pushed back, or covered by a flat ground.
- `view`: the camera that flies over the sheet (`view.md`). With it the sheet fills the picture, parts of the sheet itself with a `z` stand above or below it, and what moves leaves a streak.
- `blur`: how much of a frame the shutter is open. Without it half of one when there is a `view`, else nothing.
- `come`, `go`: how all of it comes and goes (`part/moves.md`). Without `go` it fades out at its end.

## Art::all

```rust
pub fn all(&self) -> Vec<&Part>
```

Every part in drawing order, each one before the parts inside of it.

## Art::on

```rust
pub fn on(&self, page: [f32; 2]) -> Cow<'_, Art>
```

The drawing as it lies on a picture of this size. Only a sheet with the fit `page` changes.

## Art::names

```rust
pub fn names(&self, along: bool) -> Vec<&str>
```

What its formulas may name: `NAMES`, or `ALONG` for those along a line or a text, and its beats.

## Art::table

```rust
pub fn table(&self, name: &str) -> &[Row]
```

The table of that name. An empty name takes the first table by the order of the names. A name that does not exist gives no rows.

## Art::whole

```rust
pub fn whole(&self) -> Vec<&Art>
```

The drawing and every one that lies in it, at any depth.

## Art::pictures

```rust
fn pictures(&self) -> Vec<(&str, &str)>
```

Every picture that a part or a row of a table names, those of the recording included, with the object that the part cuts out of it. A part that takes its picture from its row gives every row's.

## Art::assets

```rust
pub fn assets(&self) -> Vec<&str>
```

The ids of everything it takes from the shelf, sorted, each once. A drawing on the shelf that uses others is not followed here (`shelf/brought.md` does).

## Art::films

```rust
pub fn films(&self) -> Vec<Film>
```

What the drawing shows of the recording, each once, also in drawings from the shelf that lie in it.

## Art::moments

```rust
pub fn moments(&self) -> Vec<u32>
```

The moments among them, at most `MAX_MOMENTS`. They become stills of the look.

## Art::recorded

```rust
fn recorded(&self, deep: u8, each: &mut impl FnMut(Film, &str))
```

Goes through every picture of the recording in it with the object it is cut to, also in the drawings from the shelf that lie in it, as far down as `DEEP`.

## Art::forget

```rust
pub fn forget(&mut self, object: &str)
```

Every picture that showed only this object shows all of itself again, also in the graphics inside it. Used when the object is removed.

## Art::cut_outs

```rust
pub fn cut_outs(&self) -> Vec<(Film, String)>
```

The objects it cuts out of the recording, each with the picture it is cut out of. The renderer has to have their shapes ready.
