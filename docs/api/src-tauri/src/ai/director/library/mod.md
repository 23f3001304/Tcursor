# src-tauri/src/ai/director/library/mod.rs

The design library: ways to show something, as data. The AI looks them up with the tool `find_design`, so none of it stands in the pages that are always sent.

There are four kinds:

- a form answers a question about facts, such as "where do users drop off". It is a complete drawing with example rows.
- a layout divides the page and names its places. It is a complete drawing too.
- a treatment is the surface: colours, letters, what happens to photos, and what lies under and over all of it, such as paper, dust or light.
- a movement is one idea of how the whole picture moves.

The data lies beside this file: `forms/amounts.json`, `order.json` (ranking, spread, relation), `time.json`, `parts.json`, `ways.json` (flows, nets, steps), `places.json` (plans, maps, inside, scale), `words.json` (before and after, arguments, quotes, meanings, interface) and `large.json` (numbers, letters, posters, titles, ends), then `layouts.json`, `treatments.json` and `movements.json`.

## find

Which entries answer a question. See `find.md`.

## mix

Several entries as one drawing. See `mix.md`.

## dress

Letters that keep their room, and what a treatment does. See `dress.md`.

## Sort

The four kinds, in the order in which they are laid over each other.

## SORTS

Their names, as the AI writes them.

## named

A kind by its name.

## name

The name of a kind.

## Takes

What the main place of a layout takes.

- `any`: every form.
- `own`: every form, but the headline of the layout lies on that place, so the form keeps its own and the one of the layout goes.
- `photo`: no form, because the picture has to bleed, or to lie under letters.
- `flat`: a photo, or a form that is marked `flat`.

## Entry

One entry of the library.

- `good` (`for` in the files) says which question it answers and what its rows are, `wrong` (`not`) when to take another one, `words` what somebody may search for.
- `like` is a ready-made graphic that tells the same in more beats.
- `carry` is the id of the one part that can go on into the next picture.
- `room` are the beats of a form after a layout has taken its headline, so that it fills the room of it.
- `keeps` marks a form whose headline reads on from its number or is the picture itself. It stays in the form.
- `flat` marks a form that can stand in a strip three times as wide as high.
- `holes` are the places of a layout: id of the part, and what goes there. `main` is always one of them. `tall` says what changes on a tall picture. `takes` and `panel` say what the main place needs: with `panel` it lies on a strong colour, and a form gets its own ground there.
- `photo` is what a treatment does to each picture, `veil` the parts that lie over each picture and are cut at its box, `under` the parts below everything and `top` those above everything. They are parts and not ops of effects, because an effect is drawn before the graphics and never touches one.
- `each` is the `come` that a movement gives to one part after the other, `step` seconds apart. Its `how` may be a list, then they take turns.
- `art` is the drawing. For a treatment and for most movements it is a change that is laid over a drawing, with `parts` by id.

## is_whole

```rust
pub fn is_whole(&self) -> bool
```

Whether its `art` is a complete drawing: every form and layout, and those movements that can only be shown and not laid over something.

## art

```rust
pub fn art(&self) -> &Value
```

The drawing or the change. An entry without one is the ready-made graphic with the same key, so that no drawing is kept twice.

## FILES

The files of the library.

## library

All entries. It panics if a bundled file cannot be read.

## entry

One by its key.
