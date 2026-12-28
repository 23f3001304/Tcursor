# src-tauri/src/edit/ops/looks.rs

The ops on effects of the catalogue: `AddLook`, `UpdateLook`, `RemoveLook`, `ClearLooks` and `AddMix`. What the editor and the AI send is checked here, so a `Look` in the project is always one the engine can draw.

## MAX_PARTS

```rust
pub const MAX_PARTS: usize = 7;
```

## LookChange

```rust
pub struct LookChange {
    pub look: Option<String>,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub whole: Option<bool>,
    pub strength: Option<f32>,
    pub set: Option<BTreeMap<String, Option<LookValue>>>,
    pub rect: Option<Option<[f32; 4]>>,
    pub parts: Option<Vec<[f32; 4]>>,
    pub stills: Option<Vec<u32>>,
    pub words: Option<serde_json::Value>,
    pub made: Option<serde_json::Value>,
    pub art: Option<serde_json::Value>,
    pub stand: Option<Option<serde_json::Value>>,
    pub layer: Option<u32>,
}
```

What can be changed. Its fields lie flat in the op's JSON next to `op` and `id`. A field that is missing stays as it is. `null` for a setting goes back to the catalogue's value, and `null` for `rect` takes the box away. `words` is a change of a free text and `made` a change of a written effect, both laid over what is there (`words/patch.md`, `made/patch.md`); `null` for `made` takes it off a free text. `art` is a change of a graphic's drawing (`art/patch/mod.md`). `stand` moves the words of a ready-made look, and `null` puts them back (`stand.md`).

## kind

Which settings a kind of look keeps and what goes along when it changes. See `looks/kind.md`.

## taken

```rust
pub(crate) fn taken(doc: &EditDoc) -> Vec<(u32, u32, u32)>
```

Start, end and row of everything on the effects track, both kinds of effects. A new one of either kind takes the first row that is free of all of them. Looks for the whole video have no row.

## write

Applies the `made` change. INVARIANT: the look follows its effect. It becomes the made look of what the effect lies on, or a free text if the effect works on letters (with the ready-made effect's own words if it has none). Every made look has an effect, `Made::simple` if nothing else. A faulty change is left out without a message.

## change

Applies one `LookChange`: the kind of look, then `words`, then `art`, then `made`, then times and the rest. A faulty `words` or `art` change is ignored and what was there stays. A graphic always has an `Art`, an empty one if nothing was sent.

## apply_look

```rust
pub fn apply_look(doc: &mut EditDoc, op: EditOp)
```

- **Add**: nothing happens for an unknown key, or for a span without length unless `whole` is set. Any `LookChange` field can be sent along.
- **Update**: another `look` keeps the settings that both have and that the new one accepts. Times stay inside the recording and in order, and strength between 0 and 1. A setting the catalogue does not know or accept is left out, and one equal to the first value is not stored. Boxes are kept inside the picture, at most `MAX_PARTS` parts and `MAX_STILLS` moments.
- **Mix**: every part over the given time with its own strength and settings. A change-over only takes its natural length from the start.

### Behaviours

- `looks_and_the_older_effects_share_the_rows`
- `one_for_the_whole_video_takes_no_row`
- `a_setting_is_kept_only_while_it_differs_from_the_catalogue`
- `another_look_keeps_the_settings_both_have`
- `a_box_is_kept_inside_the_picture_and_null_takes_it_away`
- `there_are_at_most_seven_parts_and_four_moments`
- `a_mix_adds_every_part_and_a_change_over_stays_short`
- `a_copy_keeps_the_settings_and_gets_its_own_id`
- `a_change_is_read_and_written_the_same_way`

### Used by

- `src-tauri/src/edit/ops/api.rs` - the look arms of `apply`.

## known

```rust
fn known(doc: &EditDoc, mut with: LookChange) -> LookChange
```

Leaves out `only` when it names an object the project does not have.
