# src-tauri/src/ai/director/tools/edit.rs

Reading, changing, checking and finishing the draft.

## SHORTEST_VIDEO_MS

An op that leaves less than this of the video is refused.

## WHY_MAX

The longest reason.

## READ_EDIT

The draft in words. With the `id` of a graphic, that one in full.

## APPLY

Changes the draft. One call is one step for the user.

## CHECK

Runs `ai::director::check`.

## FINISH

Ends the work with a few sentences for the user.

## lengths

How long the video is now, and the recording.

With scenes it also says where the last one ends, which is where the next one will begin.

## drawing

```rust
fn drawing(w: &Workspace, id: &str) -> Result<Reply, String>
```

The whole `Art` of one graphic as JSON, the form the op `graphic` takes. An id that is no graphic is refused.

## read_edit

Shape, length, what is kept, and every block. Captions are only counted unless they are asked for. With an `id` it answers with `drawing` instead.

Scenes are marked in the list of what is kept.

## told

The words of `read_edit`.

## framed

Works out the framing for a zoom op with `on` (and `tight`), which `build` then only has to take. `None` for every other op.

## one

One op: built, applied, and taken back if nothing of the video would be left, or if a moment of its drawing waits for a word that nobody says there. An op that changes nothing is refused, because the AI would take a silent answer for a success.

## made

The blocks an op made, with their ids. A new or changed zoom also says what it shows and what its edge runs through.

## scenes

```rust
fn scenes(w: &Workspace) -> Vec<Block>
```

The scenes of the draft.

## went

```rust
fn went(was: &[Block], now: &[Block]) -> String
```

Names the scenes that an op moved and their new times. The model would otherwise put the next graphic where the scene was.

## apply

Each op on its own: one that is refused does not stop the others. The answer names what was made and what was refused and why. A call in which nothing went through makes no step. A `remove` that makes the video shorter says by how much: a clip takes its video with it, which an AI that only wants to undo a split does not expect.

When an op moved the scenes behind it, the line of that op says where they are now.

## check_draft

The answer of `check`.

## finish

Notes the closing words. The drivers end the run when they are there.
