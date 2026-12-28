# src-tauri/src/ai/director/draft/blocks/says.rs

The words about a block, as the AI reads them.

## name_of

The word serde writes for a value, such as `vertical_9x16`.

## num

A number with two decimals at most.

## area

A box as the AI writes one: `[x, y, width, height]`.

## mark_name

The user's word for one of the four marks.

## mark_more

The box of a mark, or that it follows the pointer.

## look_more

Strength, settings, box, parts and moments of an effect, those that are set.

## heard

How loud a sound is and whether it is muted, when that is not as usual.

## sound_more

The key of an effect and the moment on which it is strongest.

## speech_more

```rust
pub fn speech_more(s: &SoundItem) -> String
```

Who says it, and the words that are heard.

## music_more

The music as the AI writes it, with its moments in seconds.

## MOST_PARTS

The most parts of a graphic that are named in a list of blocks.

## parts

```rust
fn parts(art: &Art) -> String
```

A graphic in short: `like`, `style`, its tables in full, and the kind, id and text of its parts. `read_edit` with its id gives all of it.

## own

```rust
pub fn own(k: &Look) -> Option<(&'static str, String, String)>
```

For a graphic, a free text or a written effect: the op it belongs to (`graphic`, `text` or `effect`), its name (what the graphic `say`s, the words, or the effect's name) and the rest. `None` for a catalogue look.

## brief

A ready-made effect that nobody changed is written as `{"like": key}`, any other one in full.

## line

```rust
pub fn line(b: &Block) -> String
```

One line about a block, with its op and id: `zoom z0 2x: 4 to 8, follows the pointer`. An effect or music that is on all the time says `whole video` where the times would stand.

## only

```rust
pub fn only(k: &Look) -> String
```

What a look is for, when that is not everything, as the AI wrote it.
