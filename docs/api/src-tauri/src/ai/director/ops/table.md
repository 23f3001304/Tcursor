# src-tauri/src/ai/director/ops/table.rs

The 23 ops, as data: `style`, `zoom`, `cut`, `speed`, `trim`, `split`, `join`, `move_clip`, `dissolve`, `layout`, `text`, `effect`, `graphic`, `sound`, `caption`, `look`, `mix`, `mark`, `camera`, `aspect`, `change`, `remove`, `clear`.

To add one, write it here and give it an arm in `build`. The schema, the check of its fields and the error messages follow from the entry.

## CHANGE

The name of the op that changes a block. It is read in its own way: every field of the op that makes such a block is allowed, and none is needed.

## LAYOUTS

The layouts of the webcam.

## MARKS

The four marks.

## ASPECTS

The shapes of the finished video.

## CLEARS

What `clear` can empty.

## FROM

The begin of a stretch.

## TO

The end of a stretch.

## LAYER

The row of a block.

## OPS

The list.

`scene` makes film without the recording; its rules are in `build/scenes.rs`, and the how-to page `scenes` tells the model how to use it. `captions` makes subtitles out of what the tool `speak` said.

## spec

```rust
pub fn spec(name: &str) -> Option<&'static OpSpec>
```

An op by its name.
