# src-tauri/src/ai/director/draft/plan.rs

What the AI did, step by step, in a form that can be shown, switched off in parts, saved in a file and repeated later.

## Act

```rust
pub struct Act { pub op: EditOp, pub made: Vec<String> }
```

One edit of the draft with the ids of the blocks it made there.

## Step

```rust
pub struct Step { pub id; pub why; pub what; pub at_ms; pub acts: Vec<Act>; pub blocks: Vec<Block> }
```

One `apply` call. `why` is the AI's reason in the user's words, `what` counts what is in it, and `at_ms` is where it begins. `what`, `at_ms` and `blocks` are filled in by `settled`.

## Plan

```rust
pub struct Plan {
    pub steps: Vec<Step>,
    pub note: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sketch: Vec<String>,
}
```

Everything that is offered, with the AI's closing words and the pages of its storyboard, if it drew one. This is also the shape of `ai-plan.json`.

## id_of

The block an op is about, or `None`. It goes through serde, so an op added to the app later is understood without a change here.

## with_id

The same op about another block.

## removes

Whether an op takes a named block away.

## counted

The letters and the number of an id, so `look9` comes before `look10`. Blocks that one op makes are told apart by their order.

## act

```rust
pub fn act(doc: &mut EditDoc, op: EditOp, newest: &mut Option<String>) -> Option<Act>
```

Applies one op and says which blocks it made. An op about `$new` means the block that the op before it made; without one there is nothing to do and the answer is `None`.

## plural

A number of blocks in the user's words: `2 zooms`.

## what

The second line of a row of the plan card. Up to three effects and marks are named, a free text by its words in quotes; more are counted. A found object is named too.

A step that made scenes says how many. The clips around them only came from the place they were put into.

## settled

```rust
pub fn settled(steps: &[Step], draft: &EditDoc) -> Vec<Step>
```

The steps as the user should see them. The AI tries things and takes some back. A block that one step made and a later one removed leaves the plan with everything that was said about it, and a step with nothing left disappears.

### Behaviors

- Only an explicit removal counts. A cut that melted into its neighbour has lost its id and still cuts.
- An id is given again once its block is gone, so what is meant by it is asked of `Told` (`told.md`). "Take away the user's zooms, then add my own" keeps both halves.
- When one op made several blocks and only some were removed, the op and the removals both stay.

### Used by

- `workspace.rs` (`plan`).
