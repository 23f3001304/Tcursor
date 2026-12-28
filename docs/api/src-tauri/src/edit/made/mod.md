# src-tauri/src/edit/made/mod.rs

A `Made` is an effect that somebody wrote instead of picking from the catalogue: a person, the AI, or a ready-made one that was opened and changed. It is data only: a few sliders, a few colours and up to `MAX_PASSES` parts whose settings are formulas. The engine turns the formulas into shader code (`export/looks/made`), so a new effect needs no new code. A look on the timeline carries it in `Look::made`; a free text can carry one too, which then works on its letters.

**Parts.** Each part is `pixels` (works on every point of the picture, `parts/pixels.md`) or `sheets` (up to 400 sheets in space, `parts/sheets.md`). They run in order and each works on what the one before it left.

**Names in formulas.** Lengths are in picture heights with y down, times in seconds (lists in `names.md`). A formula knows, in this order:

- the names known everywhere (`t`, `p`, `k`, `s`, the pointer, the last clicks, the chosen box, the window and so on),
- the point (pixels) or the sheet corner (sheets), and for colour formulas also what is seen there,
- the keys of the effect's own knobs,
- the steps of the part's `with`, each after the ones before it.

The camera and size formulas of sheets are worked out once for a frame, so they know only the everywhere names and the knobs, not corner names and not `with` steps.

**`like` and patches.** A change is a JSON object laid over a `Made` (`patch.md`). Objects merge key by key, `null` puts a value back to its default, and lists (`knobs`, `tones`, `parts`) replace the old list whole. `like` with the key of a ready-made effect (`recipes/mod.md`) replaces everything first, and the rest of the change is laid over that. A `like` equal to the one already there changes nothing.

The same keys are described for the AI in `ai/director/prompt/how/effects.md`.

**The ground.** `ground` says how much of the flat colour under an effect's sheets shows, 1 by default. At 0 the picture is seen behind the words. A recipe whose ground is drawn by a pixel part has a knob called `ground` instead.

**The word.** `word` gives the effect a word whose letters its pixel formulas can use as shapes: `word(x, y)`, `letter_at(i, u, v)` and `word_hole(x, y)`. It stands in the middle of the picture and as large as it fits. It is not a text on the timeline.

## MAX_KNOBS

```rust
pub const MAX_KNOBS: usize = 8;
```

## MAX_TONES

```rust
pub const MAX_TONES: usize = 6;
```

## MAX_PASSES

```rust
pub const MAX_PASSES: usize = 6;
```

The most parts an effect may have.

## On

```rust
pub enum On { Picture, Window, Cut, Space }
```

What the effect lies on: the finished picture, the window with the pointer drawn on top afterwards, the change from one clip to the next, or a window that left its place and stands in space. Written in lower case.

## On::ALL

All four.

## On::look

```rust
pub fn look(self) -> &'static str
```

The catalogue key that holds such an effect: `made-picture`, `made-window`, `made-cut` or `made-space`. Each must exist in the catalogue, because its place there says when it is drawn.

## is_made

Whether a catalogue key is one of those four.

## Knob

```rust
pub struct Knob { pub key: String, pub name: String, pub from: f32, pub to: f32, pub at: f32 }
```

A slider of an effect. Formulas read its value by `key`; `name` is what the user sees, `at` is where it begins.

## Knob::value

```rust
pub fn value(&self, set: &BTreeMap<String, LookValue>) -> f32
```

The user's setting clamped to `from..to`, or `at` when there is none or it is not a finite number.

## Made

```rust
pub struct Made { pub like: String, pub name: String, pub say: String, pub on: On, pub knobs: Vec<Knob>, pub tones: Vec<String>, pub come: f32, pub go: f32, pub ease: Ease, pub fps: f32, pub ground: f32, pub word: Option<Word>, pub past: f32, pub flash: String, pub parts: Vec<Part> }
```

- `like`: the ready-made effect it began with, empty for one written from nothing.
- `tones`: colours as `#rrggbb`.
- `past`: how many seconds back the effect may look with `ago` and the functions `past_red` to `past_lum`, up to `MOST_PAST`. 0 keeps no pictures and is not written.
- `flash`: a formula for how bright the flash of the effect is, 0 to 1. Everything of the effect that gets bright or dark at once has to come from the name `flash`, because only that value is kept to three flashes in a second. Not written when empty.
- `come`, `go`: seconds in which `p` rises from 0 to 1 and falls back. Default 0.5 each.
- `ease`: the curve of those ramps.
- `fps`: the effect's own clock goes in steps of this rate, as drawn animation. 0 is smooth.
- `word`: see above. Not written down when there is none.

## Made::on_words

Whether any part works on the letters of a text (`pixels` with `words`, or sheets `of` words). Such an effect can only live on a free text.

## Made::has_sheets

Whether any part is made of sheets.

## Made::simple

```rust
pub fn simple(look: &str) -> Made
```

A small effect to begin with for one of the four made looks: darkened edges, a ring at each click, a smear across a cut, or sheets that turn. An unknown key counts as `made-picture`.

## Made::knob_keys

The keys of the knobs, in order.

## check

Reads the formulas and says what is wrong. See `check.md`.

## commands

The IPC command for trying a change. See `commands.md`.

## names

What formulas may name. See `names.md`.

## parts

Pixel and sheet parts. See `parts/mod.md`.

## recipes

The ready-made effects. See `recipes/mod.md`.

## word

A word used as a shape. See `word.md`.

## Knob::names

The names of a choice instead of a slider. The value is 0 for the first, 1 for the second. Not written when there are none.

## Made::flashes

```rust
pub fn flashes(&self) -> bool
```

Whether it has a formula for its flash.

## Made::looks_back

```rust
pub fn looks_back(&self) -> bool
```

Whether pictures from before have to be kept for it: `past` is above 0 and a part asks for them.

## Made::shows_moments

```rust
pub fn shows_moments(&self) -> bool
```

Whether its pixels show other moments of the recording (`still`). Without chosen moments the plan takes four of its own.
