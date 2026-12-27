# src-tauri/src/shell/brand_icon/mod.rs

The icon in the taskbar, which moves, and the progress bar on it during an export. Nothing here can fail a recording or an
export: whatever goes wrong, the icon just stays as it is.

What it shows: the opening of the logo once when the program starts, then its waves, round and round. During a recording it is
the red icon and stands still, so nothing on the screen moves that does not have to. After an export that worked, the sun hops.

## start

```rust
pub fn start(window: WindowHandle, scale: f64, platform: Arc<Platform>)
```

Begins, on a thread of its own that ends with the window. The icons are made for the scale of the screen the window starts on
(32 points); the taskbar itself makes them smaller.

## set_moving

```rust
pub fn set_moving(moves: bool)
```

The setting "Moving taskbar icon" (`ui.animated_brand`). `commands::set_settings` calls it with every change.

## set_recording

```rust
pub fn set_recording(recording: bool)
```

True once a take really runs, false once it was taken out of the recorder. A pause still counts as a recording.

### Used by

- `src-tauri/src/session/record/recorder.rs` (`start_recording`), `src-tauri/src/session/record/recorder_stop.rs`.

## worked

```rust
fn worked(before: u8, pct: Option<u8>) -> bool
```

Whether an export has just ended well, from the progress before and now. Nothing says it here, but one that got to its end
did.

## set_export_progress

```rust
pub fn set_export_progress(app: &AppHandle, pct: Option<u8>)
```

`Some(p)` shows the progress bar at `p`, `None` takes it away, and lets the sun hop if the export worked.

### Used by

- `src-tauri/src/export/pipeline/run.rs` (`run_export`) - `None` once the export settles, whichever way.

## progress_state

```rust
fn progress_state(pct: Option<u8>) -> tauri::window::ProgressBarState
```

The state for a given percent, at most 100. `None` gives the status `None`, which is what hides the bar; no `progress` alone
would not.
