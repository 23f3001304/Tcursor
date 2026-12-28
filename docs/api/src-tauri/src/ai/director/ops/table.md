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

## PLACES

Where a text may stand.

## CLEARS

What `clear` can empty.

## FROM

The begin of a stretch.

## TO

The end of a stretch.

## LAYER

The row of a block.

## OLD_TEXT

The fields a `change` of an older text block takes (kind, second line, place, size, style, how it enters and leaves). New texts are made with `text`, which takes `words`, `made` and `set` instead, so this spec is not in `OPS`.

## OPS

The list.

## spec

```rust
pub fn spec(name: &str) -> Option<&'static OpSpec>
```

An op by its name.
