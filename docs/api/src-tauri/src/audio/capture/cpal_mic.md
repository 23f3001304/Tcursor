# src-tauri/src/audio/capture/cpal_mic.rs

Opens a microphone via CPAL, converts incoming samples to i16, and streams them into a WAV file while supporting pause and latency-corrected start-time stamping. The key property is the first-sample timestamp: it subtracts the device's reported input latency so the mic track aligns to when sound was actually captured, not when the OS callback fired, eliminating a class of A/V drift without a manual offset. The stamping, the pause arithmetic and the handling of dropouts live in `audio/track.rs`, shared with the system sound.

## CpalMicHandle

```rust
pub struct CpalMicHandle {
    stream: cpal::Stream,
    writer: Arc<Mutex<Option<Track>>>,
    alarm: Arc<Alarm>,
}
```

Owned handle to an active microphone capture stream. Dropping `stream` stops CPAL callbacks; `stop()` additionally finalizes the WAV file.

- `stream: cpal::Stream` - *Live CPAL input stream. CPAL stops calling the callback when `Stream` is dropped, tying stream lifetime to this handle.*
- `alarm: Arc<Alarm>` - reports a lost device or a failed write to the user, once.
- `writer: Arc<Mutex<Option<Track>>>` - *Shared with the capture callback so samples reach the WAV from the audio thread. The `Option` lets `stop()` take ownership for `finalize()` without leaving a dangling reference inside the `Arc`.*

### Used by

- `session/recorder_threads.rs` - calls `CpalMic::open` and stores the returned handle; calls `stop()` when recording ends.

## CpalMicHandle::keep_up

```rust
pub fn keep_up(&self)
```

`Track::keep_up` under the writer lock: lets a source that has gone quiet write its silence as it happens. Called on every poll wake by the thread that owns the stream.

## CpalMicHandle::stop

```rust
pub fn stop(self) -> std::io::Result<()>
```

Stops audio capture and writes the WAV header with the correct data-length fields.

### Implementation

1. Drop `self.stream`. *Why drop first:* CPAL stops calling the callback immediately, so no new writes can race with the finalize below.*
2. Lock `self.writer` and call `.take()` to replace the inner value with `None` and obtain the `Track`. If already taken, finalization is skipped silently.
3. Call `Track::finalize()` to flush the hound buffer and write the RIFF chunk-size fields.

### Returns

`std::io::Result<()>` - propagates any I/O error from WAV finalization. Stream teardown errors are not surfaced.

## CpalMic

```rust
pub struct CpalMic;
```

Stateless factory for microphone capture streams. All configuration is passed to `open`; all state lives in the returned `CpalMicHandle`.

### Used by

- `session/recorder_threads.rs` - calls `CpalMic::open` on the recording thread to start mic capture.

## CpalMic::open

```rust
pub fn open(
    device_name: Option<&str>,
    wav_path: &str,
    paused: Arc<AtomicBool>,
    time: TrackClock,
    level: Option<Arc<LevelSlot>>,
    warn: Notify,
) -> anyhow::Result<CpalMicHandle>
```

Opens a named or default input device, builds an audio callback that writes samples to WAV, and returns a handle to the live stream.

### Inputs

- `device_name: Option<&str>` - Name of the input device to open. *Why:* lets the caller select a specific microphone from user settings; `None` picks the OS default.*
- `wav_path: &str` - Destination WAV file path. *Why:* microphone audio is written independently from system audio so each can be mixed or muted separately at export.*
- `paused: Arc<AtomicBool>` - Shared pause flag. *Why:* when set the callback drops incoming samples so paused time is excluded from the WAV without stopping and restarting the stream.*
- `time: TrackClock` - the take's clock, its pause ledger and the counter that receives the recording time of the first sample. *Why the ledger:* the counter becomes `mic_ms`, which is compared with frame times that have pauses taken out; a mic opened after a pause (a switch) would otherwise land late by the paused span.*
- `level: Option<Arc<LevelSlot>>` - Receives each block's RMS for the HUD's live meter. *Why a slot and not a callback that emits:* this runs on a realtime callback thread, which may not block, allocate or emit; `LevelSlot::push` is a single relaxed `fetch_max`, and the owning thread does the emitting. `None` skips the measurement entirely (`default_input`, tests).*
- `warn: Notify` - told once if the device disappears or the file can no longer be written while the take runs. *Why:* this used to go to stderr only, so unplugging a headset left the rest of the take without a voice and nothing on screen said so.*

### Implementation

1. Enumerate CPAL input devices via `default_host()`. Match by exact name when `device_name` is `Some`; error if not found. Use `default_input_device()` when `None`; error if absent.
2. Query `default_input_config()` to get `sample_rate` and `channels`.
3. Create a `Track` at `wav_path` for the discovered format.
4. Clone `writer` into `w2` for the callback closure.
5. Build the callback depending on `sample_format`:
   - `F32`: if `paused`, return early. Push `block_rms_f32(data)` to `level`. Clamp each sample to `[-1.0, 1.0]`, scale to `i16::MAX`, and hand the block with its `latency_ms` to `Track::write`.
   - `I16`: the same without the conversion.
   - Other formats: bail with an unsupported-format error before the stream is started. *Why bail before play:* prevents a half-open stream leaking resources.*
6. Call `stream.play()` to begin receiving callbacks.
7. Return the handle.

### Returns

`anyhow::Result<CpalMicHandle>` - errors from device enumeration, config query, WAV creation, or stream building are propagated with context.

## CpalMic::default_input

```rust
pub fn default_input(wav_path: &str) -> anyhow::Result<CpalMicHandle>
```

Convenience wrapper around `open` using the system default device, no pause (`AtomicBool::new(false)`), a fresh `TrackClock` over a real `SystemClock`, no level slot and no warnings. Intended for integration tests and simple command-line usage where shared state is not needed.

### Inputs

- `wav_path: &str` - Path for the output WAV file. *Why:* callers that do not need pause or sync coordination still need to direct the output somewhere.*

### Returns

`anyhow::Result<CpalMicHandle>` - same error surface as `open`.

**Poison tolerance on the driver callback (cleanup batch 3, 2026-09-15).** Both stream callbacks take the writer lock with `.lock().unwrap_or_else(|e| e.into_inner())`, the same shape `asr/commands.rs` uses, rather than `.unwrap()`. A writer thread that panicked while holding the mutex used to poison it, and the next audio block would then panic on the driver's own thread mid-take, which the driver reports as a stream error and the take loses its audio from that point. Continuing to write through a poisoned lock is the right call here: the writer's state is a file handle and a sample count, nothing a half-finished write can corrupt beyond the block that was in flight.
