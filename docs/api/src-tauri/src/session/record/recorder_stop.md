# src-tauri/src/session/record/recorder_stop.rs

The Stop half of the recorder command surface, split from `recorder.rs` (which owns the session state and Start/Pause/Resume) so both stay under the 200-line cap.

## RecordingResult

```rust
#[derive(Serialize)]
pub struct RecordingResult { pub folder: String, pub frames: u64 }
```

Returned by `stop_recording` to the frontend.

- `folder: String` - absolute path to the project directory. *Why:* the frontend passes this path back to `preprocess_project`, `export_project` and the editor commands.
- `frames: u64` - total successfully encoded video frames. *Why:* informational for the UI; also useful when diagnosing a drop in frame count.

## StoppingGuard

```rust
struct StoppingGuard<'a>(&'a Recorder);
```

Clears `Recorder::stopping` when `stop_take` leaves scope, however it leaves. *Why a guard and not a store at the end:* a panic anywhere in the teardown would otherwise leave the flag stuck on, and a stuck flag means every later `start_recording` returns `"already recording"` - the Record button dead for the rest of the session. Its `Drop` takes the `inner` lock before clearing, so "a start either sees `stopping`, or sees a fully torn-down recorder" is an ordering guarantee rather than an accident of timing.

## stop_recording

```rust
#[tauri::command]
pub async fn stop_recording(app: tauri::AppHandle) -> Result<RecordingResult, String>
```

Signals all threads to stop (the take-wide `stop` and the current mic thread's own `mic_stop`, see `switch_mic`), joins them in dependency order, takes the `SegmentLog` for `sync.json`, persists input data, `sync.json`, and `project.tcursor`, and returns the `RecordingResult`. A thin `async` wrapper: the work is `stop_blocking`, below.

**Off the main thread (sweep-2 Task 1).** `async fn` + `spawn_blocking`, the same conversion `ai::commands`, `thumbs.rs` and `preview_track.rs` already had. As a sync `#[tauri::command] fn` this ran on the whole app's main thread while it joined the mic and system-audio threads (each a 50 ms poll loop plus a WAV-header finalize), gzip-compressed and wrote the entire mouse-event log, and then joined the video pipeline - which waits for the encoder to close its pipe and write the `moov` atom of a potentially multi-GB MP4. On a long 4K recording that froze the HUD outright: no repaint, no "Saving..." spinner motion, no input, for the whole finalize.

`recorder: tauri::State<'_, Recorder>` is not in the signature because a `State<'_, T>` cannot cross into `spawn_blocking` (its lifetime is not `'static`); `stop_blocking` re-derives it from the `AppHandle` instead. Both were injected params, so the JS call (`invoke("stop_recording")`) is unchanged.

### Inputs

- `app: tauri::AppHandle` - resolves the `Recorder` managed state inside the blocking closure, and the main window whose icon is swapped back to normal. The icon swap is brand flair only - never fails the command.

### Returns

`Ok(RecordingResult)` with the project folder and frame count. `Err(String)` if the video thread panicked, the video finalize failed, or the `spawn_blocking` task itself failed to join. **An `Err` no longer means the take is lost:** the project folder is fully written first (see step 5), so the error is a report, not a discard.

## stop_blocking

```rust
fn stop_blocking(app: &tauri::AppHandle) -> Result<RecordingResult, String>
```

Resolves the `Recorder` from the `AppHandle` and calls `stop_take`, handing it a closure that swaps the icon back. Two lines; everything else is below.

## stop_take

```rust
pub fn stop_take(recorder: &Recorder, claimed: &dyn Fn()) -> Result<RecordingResult, String>
```

The whole body of the Stop, with no Tauri type in the signature, which is what lets `platform/mock/cycle_tests.rs` stop a take. Runs on a blocking-pool thread when the command drives it. Every handle it touches is thread-agnostic by construction: the Windows pointer port's `stop` and `CaptureControl::stop` post `WM_QUIT` to a *stored* thread id and then join, the hotkey and cursor-shape ports are an atomic flag plus a join, and `gpu/encoder.rs` writes the file on its own thread.

- `claimed: &dyn Fn()` - run once the take has actually been taken out of the `Recorder`, before any teardown. *Why a closure and not the `AppHandle`:* the only thing it does is `brand_icon::set_recording(app, false)`, and its POSITION is the whole point - a redundant Stop against an idle recorder must not touch the icon, so it cannot simply move up into the command. A `&dyn Fn()` is the same shape as the `Notify` the capture pipeline uses to keep Tauri out, one call site narrower.

### Implementation

1. Under ONE `inner` lock acquisition: `take` the `Running` (returning `Err("not recording")` if `None`) and set `recorder.stopping = true`. *Why `take`:* consumes the `Running`, making the state `None`. *Why the flag, set under the same lock:* everything below runs outside the lock (holding it across a multi-GB finalize would block Pause/Resume on the main thread), and until its input ports are stopped the finished take still owns the process-global mouse-hook sink - see `Recorder::stopping` for what a start racing into that window does.
2. Call `claimed()` - the command passes the `brand_icon::set_recording(app, false)` swap. Only reached once step 1 confirms a recording was actually taken, so a redundant Stop (already-idle) never touches the icon.
3. `paused_totals.pause(clock.now_ms())`: the recording clock stops at the click. Everything below takes time (joining the audio threads, writing the events), and the screen capture is still running through it; without this the video grew on after the sound had ended. Then set `stop = true` (SeqCst) - signals the audio threads (the video pipeline is stopped below) - then join `mic_thread` and `system_thread`. *Why audio first:* lightweight (50ms loop), they finish quickly.
4. `Keeper::stop`: the thread that saved the take while it ran ends, and a save under way is finished. *Why before anything is written:* an older copy could otherwise land on top of the final files. Then the three input ports are stopped and `Inputs::save` writes what they heard, before the video is stopped, so it is on the disk even if that fails.
5. `VideoSink::stop(running.video)` -> `VideoStopped` (GPU: end capture + `encoder.finish()`; ffmpeg: set halt + WM_QUIT to unblock the WGC thread + join), then `sync_log` and `save_sync` write `sync.json` and `project.tcursor`, the take goes into the list of recordings (`recents::touch`), and `Claim::release` removes `recording.lock`: nothing is left to recover.
6. `StoppingGuard` drops, clearing `stopping`. *Why only here:* the old take is fully detached from the global input hooks only once the input ports and the video have both been stopped.

*Why `VideoSink::stop(running.video)` spelled out rather than `running.video.stop()`.* Both compile - `stop` takes `self: Box<Self>`, so a `Box<dyn VideoSink>` receiver resolves - but the trait-qualified form says at the call site that this consumes the pipeline and which trait's contract applies, in a function where three other `stop`s (the flag, the mic flag, and the input ports') are also in play.
7. Return `Err(stopped.error)` if the video finalize failed (the folder is still saved; the HUD shows what went wrong), else `Ok(RecordingResult { folder, frames })`.
