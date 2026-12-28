# src-tauri/src/ai/director/draft/keep.rs

Taking the plan over into the real edit.

## replay

```rust
pub fn replay(doc: &mut EditDoc, plan: &Plan, off: &[String]) -> Vec<String>
```

Repeats the steps on the edit as it is now, without those that are switched off, and returns the reasons of the steps that no longer fit, wholly or in part.

*Why repeat and not copy the draft:* the user may have gone on editing while the AI worked. Their changes stay.

### Behaviors

- Ids of the draft are not ids of this edit. A block the plan made is found by the one its op made here. Up to the act that makes it, the same id means the user's own block (see `told.md`). If the step that made it is off, everything about it is left out without a word, because that is what the user asked for.
- A block of the user's that a step wants to change must still be there. If it is gone, the step is named as one that no longer fits.
- The objects of the recording are treated the same way. What was only for an object that is gone is left out, never put on everything.
- An op that made something in the draft and changes nothing here has no room any more. Its step is named too.

### Used by

- `desk/run.rs` (`keep`) and `workspace.rs` (`take_over`).

A scene whose step is switched off is made all the same and taken out at the very end (`without`): the times on the scenes after it were given with it there.

## without

```rust
fn without(doc: &mut EditDoc, scenes: Vec<String>, own: Vec<(&str, Vec<String>)>) -> Vec<String>
```

Takes the scenes out, with what stands on them, and gives back the reasons of the steps that lost a block by that.
