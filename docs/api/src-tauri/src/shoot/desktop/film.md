# src-tauri/src/shoot/desktop/film.rs

Films a demo in an open window with the ordinary recorder.

## LEAD_IN

```rust
const LEAD_IN: Duration = Duration::from_millis(400);
```

The recorder runs this long before the hand moves.

## stage

```rust
fn stage(at: &str, platform: &Arc<Platform>) -> Result<Window, String>
```

The window as a stage, brought to the front.

## film

```rust
pub fn film(shot: &Shot, name: &str, platform: &Arc<Platform>, recorder: &Recorder, hooks: TakeHooks, watch: &Watch) -> Result<PathBuf, Stop>
```

Records the window while the steps are played. There is no rehearsal, because nobody could take back what it did.

## play

```rust
fn play(mut stage: Window, eyes: &mut dyn Eyes, steps: &[Step], watch: &Watch) -> Result<(), Stop>
```

Plays the steps and gives the window free.

## end

```rust
fn end(recorder: &Recorder, folder: PathBuf, played: Result<(), Stop>) -> Result<PathBuf, Stop>
```

Stops the recorder. A demo that did not get to its end leaves no recording.

## propose

```rust
pub fn propose(at: &str, show: &str, platform: &Arc<Platform>, watch: &Watch) -> Result<Vec<Step>, String>
```

Finds the steps by trying them, which needs the model.
