# src-tauri/src/platform/windows/capture/gpu/hold.rs

Keeps a still screen in the recording. Windows delivers a frame only when something changes, and the export ends at the last frame, so whatever was said over a still screen after the last change used to be cut off.

## BEAT

```rust
pub const BEAT: Duration
```

500 ms: how long the screen may stand still before the last frame is sent again.

## Held

```rust
pub struct Held { pub picture: Arc<Picture>, pub sent_ms: u64 }
```

- `picture: Arc<Picture>` - the last ENCODED frame, in our own picture. *Why not the capture's texture:* that one is reused, and during a pause it goes on to hold things the user did not mean to record.
- `sent_ms: u64` - the recording time of the last frame sent.

## Cap::hold

```rust
pub(super) fn hold(&mut self) -> anyhow::Result<()>
```

Sends the held frame again, stamped now. Does nothing if nothing has been encoded, if the recording clock has not moved, or if the graphics device is gone (an encoder given a dead texture never comes back).

## Cap::beat

```rust
pub(super) fn beat(&mut self) -> bool
```

Called every `BEAT` by the thread `record::launch` starts. Holds the frame if the screen has been still that long and the take is not paused; `false` once this capture is done. *Why during the take and not only at Stop:* the encoder fills a gap with 60 copies a second, so ten still minutes made Stop take over a minute, and it gives the last frame the length of the gap before it, which doubled the file. Test: `a_still_screen_keeps_beating_so_the_stop_stays_quick`.

## Cap::fail

```rust
pub(super) fn fail(&mut self, e: &anyhow::Error)
```

The encoder refused a frame: stop feeding it and tell the user, which makes the HUD stop and save. The capture library ends its thread on such an error without calling anything, so the HUD used to go on counting. Says nothing if `watch` has already told the user that the encoder is stuck. Tests: `an_encoder_that_cannot_open_ends_the_take`, `a_file_that_can_no_longer_be_written_cannot_hang_the_stop`.

## Cap::close

```rust
pub(super) fn close(&mut self) -> Option<String>
```

Holds the last frame up to now, finalizes the MP4 and returns the error if that failed. Shared by Stop and `on_closed`; a second call returns the first one's result.

Tests: `a_still_screen_is_recorded_up_to_the_stop`, `a_still_window_that_closes_keeps_its_last_seconds`, `nothing_shown_during_a_pause_reaches_the_file`.
