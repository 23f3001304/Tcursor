# src-tauri/src/shell/brand_icon.rs

Dynamic app icon + Windows taskbar progress (Task 39 - "the wave lives"): swaps the main window's icon between the normal brand mark and a REC-lit variant while recording, and drives the taskbar progress bar during export. Both are pure brand flair - graceful no-ops on any failure, so a window-manager quirk or a headless run can never turn a decorative touch into a crash or a stuck recording/export. It lived in `win/sys/` with `#[cfg(windows)]` gates until cross-platform Phase 1, Batch B (2026-09-15); the gates went because nothing here is a Windows API call - Tauri implements `set_icon` and `set_progress_bar` on every desktop platform, and a platform that lacks one returns `Err`, which is ignored like every other failure. The one thing still worth knowing for Studio: both functions look up the window named `"main"`, so a second window does not get the REC icon or the progress bar today.

## ICON_NORMAL

```rust
const ICON_NORMAL: &[u8] = include_bytes!("../../icons/icon.png");
```

The existing 512x512 RGBA8 app icon, embedded at compile time - unchanged, reused rather than regenerated.

## ICON_REC

```rust
const ICON_REC: &[u8] = include_bytes!("../../icons/icon-rec.png");
```

A same-size, same-style icon variant, embedded at compile time, generated from `icons/source.svg` with the REC dot enlarged (r=7 -> 11) and given a soft glow - keeping the tile/wave/shadow layers pixel-identical to `ICON_NORMAL` so only the dot itself reads as "lit".

## set_recording

```rust
pub fn set_recording(app: &AppHandle, recording: bool)
```

Swap the main window's icon: the REC-lit variant while `recording`, else the normal mark.

### Inputs

- `app: &AppHandle` - resolves the `"main"` webview window (`get_webview_window("main")`, same lookup `commands::set_capturable` uses).
- `recording: bool` - which icon to show. *Why a bool, not richer state:* the recorder only has two icon-relevant states - paused counts as `true` (still visually "recording"; only Stop clears it) - so a bool is the whole contract.

### Behavior

Decodes the matching bytes via `decode_png` and calls `win.set_icon(img)`, both `?`-free (`let Some(..) = .. else { return }` / `let _ =`) - any failure (missing window, undecodable bytes, OS rejection) is silently swallowed.

### Used by

- `src-tauri/src/session/record/recorder.rs` (`start_recording`, `stop_recording`) - `true` once a recording session is actually stored in `Running`; `false` once one is actually taken out of it.

## set_export_progress

```rust
pub fn set_export_progress(app: &AppHandle, pct: Option<u8>)
```

Drive the Windows taskbar progress bar from an export's percent-complete.

### Inputs

- `app: &AppHandle` - resolves the main window, same as `set_recording`.
- `pct: Option<u8>` - `Some(p)` shows a normal-state bar at `p`; `None` clears it.

### Behavior

Calls `win.set_progress_bar(progress_state(pct))`, swallowing any failure.

### Used by

- `src-tauri/src/export/pipeline/run.rs` (`run_export`) - `Some(p)` on each progress tick (mirroring the `"export-progress"` event), `None` once the export settles (success or error) so a finished run never leaves a stale bar.

## progress_state

```rust
fn progress_state(pct: Option<u8>) -> tauri::window::ProgressBarState
```

Pure: the `ProgressBarState` for a given percent - split out from `set_export_progress` so the mapping itself is unit-testable without a real window.

### Inputs

- `pct: Option<u8>` - see `set_export_progress`.

### Returns

`Some(p)` -> `ProgressBarState { status: Some(Normal), progress: Some(p.min(100) as u64) }`. `None` -> `ProgressBarState { status: Some(None), progress: None }` (the `None` *status* variant is what actually hides the bar; `progress: None` alone would not).

### Behaviors

- `progress_state_some_is_normal_status_clamped_to_100` - `Some(250)` (exercising the clamp even though a real `u8` progress tick can't exceed 100 in practice) resolves to `Normal` status and `progress: Some(100)`.
- `progress_state_none_clears_the_bar` - `None` resolves to `status: Some(ProgressBarStatus::None)`, `progress: None`.

## decode_png

```rust
fn decode_png(bytes: &[u8]) -> Option<tauri::image::Image<'static>>
```

Decodes PNG bytes (`ICON_NORMAL` or `ICON_REC`) into a Tauri `Image` with `export::pipeline::pngio::rgba`, so Tauri's `image-png` feature and its decoder stack are not needed. `None` when the bytes do not decode.

### Behaviors

- `both_bundled_icons_decode_to_nonzero_rgba` - both icons decode to non-zero sizes with `width * height * 4` bytes.
