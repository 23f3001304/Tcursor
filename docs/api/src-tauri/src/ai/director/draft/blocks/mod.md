# src-tauri/src/ai/director/draft/blocks/mod.rs

Every block of an edit in one shape, whatever list of the `EditDoc` it lives in. The tools, the plan and the checks all read this instead of ten lists. The words about a block are in `says.md`.

## says

The names and descriptions. See `says.md`.

## BlockKind

What a block is: zoom, cut, speed, clip, layout, text, caption, look, mark, camera, sound, music or voice. A look is an effect from the catalogue (a free text and a written effect are looks too), a mark is one of the four that point at or hide a part of the screen, camera is a move of the webcam. The op `sound` makes both sounds and music, and the tool `speak` makes voices, but they are counted and cleared apart. `text` is the older text block.

## BlockKind::words

```rust
pub fn words(self) -> (&'static str, &'static str)
```

The name of the op that makes such a block, and the word for several of them, which `clear` takes.

## Block

```rust
pub struct Block { pub kind: BlockKind, pub id: String, pub from: u32, pub to: u32, pub layer: u32, pub name: String, pub more: String, pub by: Option<&'static str> }
```

Times are milliseconds of the recording. `more` is what else matters about it, for the AI only, and `by` is the op that made it when the kind does not say so (`text`, `effect` or `graphic` for a look). Neither travels to the interface or into a saved plan.

## Block::op

The op that makes this block: `by`, else the kind's.

## Block::many

The word `clear` takes for it. A free text counts as `texts`, a graphic as `graphics`.

## blocks

```rust
pub fn blocks(doc: &EditDoc) -> Vec<Block>
```

All of them: clips, cuts, speeds, zooms, layouts, looks, marks, texts, captions, webcam moves, sounds, in this order. What is on for the whole video has no end.

## SCENE

```rust
const SCENE: &str = "Scene";
```

The name of a clip without a recording. Its `by` is `scene`, so that the model reads and changes it with the fields of that op.

## ids

The ids of all blocks. Two of these sets, before and after an op, tell what the op made.
