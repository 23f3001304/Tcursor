# src-tauri/src/edit/look.rs

One effect of the catalogue in the project. In the code it is a "look", so it is not mixed up with the older `EffectRegion` (`effect.md`); the interface says "effect" for both. The TypeScript twin is `src/shared/looks/types.ts`.

## DEFAULT_STRENGTH

```rust
pub const DEFAULT_STRENGTH: f32 = 0.6;
```

## MAX_STILLS

```rust
pub const MAX_STILLS: usize = 4;
```

## LookValue

```rust
#[serde(untagged)]
pub enum LookValue { Amount(f32), Word(String) }
```

What a setting holds: an amount from 0 to 1, or a word (a choice, a colour as `#rrggbb`, or the person's own text). In JSON it is a plain number or a plain string.

## Look

```rust
pub struct Look {
    pub id: String,
    pub look: String,
    pub start_ms: u32,
    pub end_ms: u32,
    pub whole: bool,
    pub strength: f32,
    pub set: BTreeMap<String, LookValue>,
    pub rect: Option<[f32; 4]>,
    pub parts: Vec<[f32; 4]>,
    pub stills: Vec<u32>,
    pub words: Option<Box<Words>>,
    pub made: Option<Box<Made>>,
    pub art: Option<Box<Art>>,
    pub stand: Stand,
    pub only: Option<Only>,
    pub layer: u32,
    pub flush: (bool, bool),
}
```

- `look` - *the key in `export/looks/catalog.json`. A key this version does not know is kept in the file and not drawn.*
- `whole` - *on from the first frame to the last. The times stay as they were, for when it is switched back.*
- `set` - *only what differs from the catalogue, so a better first value in a later version reaches old projects too.*
- `rect`, `parts` - *places on the recording, as fractions `[x, y, w, h]`. Without them the effect follows the pointer, or finds the parts itself.*
- `stills` - *moments of the recording in ms, at most `MAX_STILLS`. Empty means the engine chooses.*
- `words` - *the recipe of a free text (`words/mod.md`). No other look has one.*
- `made` - *an effect that was written, not picked (`made/mod.md`). A free text can have one too, which works on its words.*
- `art` - *the drawing of a graphic (`art/mod.md`). No other look has one.*
- `stand` - *how the words of a ready-made look are moved from their usual place (`stand.md`).*
- `only` - *for one object alone, or for everything but it (`object.md`). Missing: for everything.*
- `layer` - *the row on the effects track, shared with the older effects. The higher row lies on top. Of two change-overs only the higher one shows, then the later start.*

Fields that were never changed are not written to `edit.json`.

### Behaviours

- `a_look_with_only_its_name_and_times_gets_the_usual_rest`
- `what_was_never_changed_is_not_written_down`
- `everything_that_was_changed_comes_back`
- `a_whole_number_is_an_amount_and_digits_in_quotes_are_words`

`flush` is never saved. `remap_doc` sets it when the start or the end lies on a hard cut into or out of a scene: then nothing fades there.
