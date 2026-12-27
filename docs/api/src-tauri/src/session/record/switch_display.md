# src-tauri/src/session/record/switch_display.rs

Changing the recorded display (or window) while a take runs, from the HUD's Sources sheet (2026-09-14, `docs/superpowers/specs/2026-09-14-mid-take-source-switching-design.md`).

Two things move together and the take survives only if both do.

- **The pixels** move by restarting the WGC capture into the SAME encoder (`gpu/restart.rs`), so `video.mp4` stays one stream at the first display's size and every later frame is fitted into that canvas by `gpu::fit` / `frame_fit::letterbox`.
- **The input streams** move by mapping their coordinates at the hook (`events::follow`), because `events.json` carries one `ScreenInfo` and the export subtracts that one origin. Without the mapping a click on the second monitor would be drawn on the first monitor's picture, a whole screen width away.

Nothing about the switch reaches the editor or the export: `sync.json`'s `display_switches` is for the record only, and `preprocess` has nothing to merge because a display switch produces no segment file.

The switch is also RECORDED, not just performed: each entry carries the new capture's `(w, h)` so the render can crop the fitted picture out of the canvas (`export::render::spans`).

## switch_display

```rust
#[tauri::command(async)]
pub fn switch_display(target_id: String, recorder: State<'_, Recorder>, platform: State<'_, Arc<Platform>>, app: AppHandle) -> Result<(), String>
```

Switches the running take to `target_id` (`window:0x…` or `display:N`, the same ids `commands::list_displays` hands the HUD). `Err("not recording")` when no take is running; `Err("switching needs the GPU encoder; turn the compatibility encoder off")` when the take is on the legacy ffmpeg pipeline, whose rawvideo pipe is sized once at start and cannot be restarted into.

Everything happens under the recorder lock, so a switch cannot interleave with Pause, Resume or Stop.

### Implementation

1. Lock `Recorder::inner` and take `&mut Running`.
2. Build a `ports::capture::CaptureRequest` from the take's own `clock` / `stop` / `paused` / `paused_totals`, a fresh `record-ended-early` emitter, `fps` from `platform.system.primary_refresh_hz().min(60)`, `prefer_compatibility: false`, `with_cursor: false` and `on_size` from `log_sizes(segments, target, Some(at_ms))`. *Why fps is recomputed rather than remembered:* the encoder is already built, so this value only sets the new capture's `MinimumUpdateIntervalSettings` floor. *Why `output` is the take's own `video.mp4`:* a switch keeps the encoder, so the file it is writing does not change; the field is the truth about where the frames go, not a placeholder. *Why the cursor is still off:* it is captured as its own layer (`ports::input::CursorShapePort`), which is what keeps every cursor style switchable in the editor.
3. `at_ms` from `recording_ms` (the pause-compressed recording clock, see "The switch instant" below), then `platform.capture.bounds(&target)` for the target's `CaptureGeometry`: a monitor's rectangle, or a window's visible frame. *Why the bounds come from the capture port:* starting a capture and asking for its rectangle have to resolve the same target the same way.
4. Push `DisplaySwitch { at_ms, target_id, w, h }` into `Running.segments.displays` BEFORE the restart. The replacement capture's first frame size corrects it through `on_size`, and that frame can arrive before `switch` returns. `export::render::spans` crops the fitted picture by this size.
5. `Running.video.switch(req)`. On `Err` the record is removed again (`retain` on `at_ms`) and the error returned.
6. `Running.mouse.follow(Source { target, at, canvas: Running.screen, scaled: true })`, with `at` asked again from the capture port: a minimised window is restored by the switch, so its rectangle may differ now. It comes after the switch because until the capture has moved, the pixels are still the old display's.

*A window target switches the same way:* a window is a capture item like any other, its rect is its origin, and its frames are fitted into the canvas at whatever size WGC delivers.

*What is deliberately not done:* nothing is emitted to the HUD beyond the command's result, and the take's `ScreenInfo`, encoder, canvas size and frame rate are all left alone. The one or two frames while WGC restarts are covered by the fitter's last good frame, exactly as a window resize is today.

### The switch instant

`at_ms` is taken from `recording_ms` BEFORE `VideoSink::switch` runs, not after: the replacement capture's first frame arrives while the restart is still returning, and a stamp taken afterwards sat 5 ms behind that frame in the owner's first two-monitor take (2026-09-14), so `export::render::spans` filed the new display's first frame under the old span and drew it with its bars. Stamped first, every frame the replacement capture delivers falls after the stamp - and `spans_of` opens the span on the first of them, so the restart gap itself stays on the old display's picture.
