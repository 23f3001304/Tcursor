# src-tauri/src/ai/director/ops/build/mod.rs

Turns one op of the AI into the edits it stands for. Everything the edit itself would quietly bend or drop is refused here instead, with the reason.

## drawn

Graphics (`graphic`). See `drawn.md`.

## gone

What takes blocks and objects away. See `gone.md`.

## looks

Effects, mixes and marks. See `looks.md`.

## motion

Zooms, layouts and the webcam. See `motion.md`.

## only

The object that a look is for. See `only.md`.

## own

Free texts and written effects (`text` and `effect`). See `own.md`.

## sound

Sound effects and music (`sound`). See `sound.md`.

## style

The look of the whole video. See `style/mod.md`.

## words

Captions, and changes to older text blocks. See `words.md`.

## Ops

The edits, or the reason why not.

## Facts

What an op is checked against besides its own fields: the draft, the length, whether there is a webcam, and for a zoom with `on` the framing that was worked out for it.

## edit

An `EditOp` from its JSON form. Written this way where most fields are optional, so a field that was not given stays out.

## span

`from` and `to`.

## block

A block of the draft by its id. The refusal lists the ids there are.

## clip

The same, when it must be a clip.

## webcam

Refuses when the recording has none.

## build

```rust
pub fn build(v: &Value, f: &Facts) -> Result<Vec<EditOp>, String>
```

Reads the op and builds it. More than one `EditOp` comes back when a new block is made and then given its details, which name it `$new`.

## made

The edits of the op itself. `build` then lays over them which object they are for.

## join

A split undone: the later clip goes and the earlier one takes its video. Refused for the last clip, and where the later one does not go on where the earlier one ends.

A recorded clip and a scene are never one, even where their times touch.

## dissolve

Refused for the first clip, which has nothing before it.

## maker

The op whose fields a `change` of this block takes: an older text block takes `OLD_TEXT`, a clip is refused, any other takes the op that made it. A look made by `text` or `effect` is changed by `own::change`, a graphic by `drawn::change`.

A scene is changed with the fields of the op `scene`; other clips cannot be changed this way.

## change

Changes a block. A changed begin or end is measured against the block's other end; the edit would otherwise pull that one along and leave a block without length.

## known

A key that must be one of a list, or a refusal with the nearest ones.

## wire

The word serde writes for a value.

## newest

An op that makes a block, followed by one about `$new`.

## NEW

`$new`.
