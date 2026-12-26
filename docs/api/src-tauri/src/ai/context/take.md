# src-tauri/src/ai/context/take.rs

One recording, loaded: the document, the raw logs and the sound's silences. Everything after `Take::load` is pure, which is what lets the tests and the real-model runs build a `Take` by hand.

## Take

```rust
pub struct Take {
    pub doc: EditDoc, pub log: EventLog, pub actions: Vec<ActionEvent>,
    pub cursor: CursorTrack, pub typing: Vec<u32>,
    pub silence: Option<Vec<(u32, u32)>>, pub dur_ms: u32, pub shift: i64,
}
```

- `silence` - stretches without sound on the document's clock. `None` when no sound was recorded at all, which is not the same as `Some(vec![])`, sound that never stops.
- `shift` - ms to add to a raw log time to land on the document's clock (`edit::seed::output_shift`). Read once, so nothing downstream can disagree about when something happened. `doc` and `silence` are already on that clock.

## Take::load

```rust
pub fn load(paths: &ProjectPaths) -> Result<Take, AiError>
```

Loads the document (`load_or_seed`), the true duration (falling back to `doc.trim.out_ms`, which is 0 after a trim reset and so cannot come first), and the four logs. Only the event log is required: without it there are no clicks and no screen size, and the answer is `AiError::recording`.

## Take::clicks

Every mouse-down on the document's clock, its point as 0..1 parts of the screen, which is what `ZoomTarget::Fixed` stores and what the transcript prints. The raw positions are virtual-DESKTOP coordinates, so `coordmap::to_frame` subtracts the screen origin first. Clamped, since a click recorded during a display switch can fall outside the new screen.

## Take::layout_times

When the person switched the layout while recording, on the document's clock. Used to choose which frames to look at.

## sh

```rust
pub(crate) fn sh(t: u32, shift: i64) -> u32
```

One raw time moved onto the document's clock, stopping at 0.

## silence_of

```rust
fn silence_of(paths: &ProjectPaths, log: &EventLog) -> Option<Vec<(u32, u32)>>
```

`export::pipeline::silence::detect` over the recorded tracks, the same measurement the Remove silences command uses. It asks for a `RenderMeta`, of which only the timeline, the start and the end are read here; the rest is zero. A track that cannot be measured counts as never silent, because calling it silent would offer to cut out speech.
