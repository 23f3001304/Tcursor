# src-tauri/src/encode/ffmpeg_encoder.rs

Implements `FrameSink` by piping raw BGRA frames to a child `ffmpeg` process, always H.264 MP4, with a hardware encoder probed once and cached (`h264_nvenc`, `h264_qsv`, `h264_amf`, `h264_mf`, else `libx264`). The export has its own sink (`export_sink.md`), which shares the probe.

## FfmpegFrameSink

```rust
pub struct FfmpegFrameSink {
    child: Child,
    width: u32,
    height: u32,
    warned: bool,
}
```

Active encode session. Holds the spawned ffmpeg process and the expected frame dimensions.

- `child: Child` - *Spawned ffmpeg process. `stdin` is a `Stdio::piped()` handle to which `push` writes BGRA bytes. Closing `stdin` in `finish` signals EOF so ffmpeg flushes and exits.*
- `width: u32` - *Expected frame width, checked against every pushed frame by `write_or_skip`.*
- `height: u32` - *Expected frame height; same role.*
- `warned: bool` - *Latches `true` the first time `push` sees a dimension mismatch (e.g. a mid-record window resize on the legacy capture path), so the stderr warning fires once per session instead of once per mismatched frame.*

## write_or_skip

```rust
fn write_or_skip(w: &mut dyn Write, f: &Frame, expected: (u32, u32), warned: &mut bool) -> std::io::Result<bool>
```

The frame-size guard `push` delegates to. A dimension mismatch would misalign every later frame in the fixed-size rawvideo pipe (ffmpeg was launched with `-video_size {width}x{height}` and never re-reads it), so instead of writing misaligned bytes, a mismatched frame is skipped entirely - the encoder keeps its byte alignment and the output video simply freezes on the last good frame until dimensions match again. Takes `w: &mut dyn Write` rather than the sink's `Child` directly so it's unit-testable against a plain `Vec<u8>` without spawning ffmpeg.

### Inputs

- `w: &mut dyn Write` - The byte sink to write matching frames to (ffmpeg's stdin in production, a `Vec<u8>` in tests).
- `f: &Frame` - The frame under consideration.
- `expected: (u32, u32)` - The dimensions the pipe was opened with (`(self.width, self.height)`).
- `warned: &mut bool` - Flips to `true` on the first mismatch and gates the `eprintln!` so repeated mismatches don't spam stderr.

### Implementation

1. If `(f.width, f.height) != expected`: log `ffmpeg sink: frame {w}x{h} != expected {w}x{h}, skipping (window resized mid-record?)` once, gated on `!*warned`, then return `Ok(false)` without writing anything.
2. Otherwise write `f.bgra` in full via `w.write_all(&f.bgra)` and return `Ok(true)`.

### Returns

`std::io::Result<bool>` - `Ok(true)` if the frame was written, `Ok(false)` if it was skipped for a dimension mismatch (skipping is not a failure - callers must not count a skipped frame as encoded or record its timestamp); `Err` only if the underlying `write_all` fails.

### Used by

- `session/recorder.rs` - constructs `FfmpegFrameSink::new_vfr` for normal recording (and `new` for game mode) and boxes it as `dyn FrameSink` for the recording session.

## probe_encoder

```rust
fn probe_encoder(encoder: &str, (w, h): (u32, u32)) -> bool
```

Encodes one black frame of that size and reports success.

## SMALL

```rust
const SMALL: (u32, u32) = (320, 240);
```

The size the encoders are probed at.

## SAFE

```rust
const SAFE: (u32, u32) = (4096, 2304);
```

Every hardware encoder takes a picture up to this size.

## h264_encoder_for

```rust
pub(crate) fn h264_encoder_for(size: (u32, u32)) -> &'static str
```

The encoder for an export of this size. Beyond `SAFE` the hardware encoder is tried at that size first, because some refuse it only when the export starts; a refusal gives `libx264`.

## h264_encoder

```rust
pub(crate) fn h264_encoder() -> &'static str
```

The probed hardware encoder, cached for the process.

## BT709

```rust
const BT709: [&str; 10]
```

The output arguments that convert the BGRA input with the BT.709 matrix into limited range and tag the file as exactly that. *Why:* swscale's default matrix is BT.601, and an untagged HD file is read as BT.709 by most players, which shifts reds and greens. *Why `setparams` as well as the `-color_*` options:* for raw input ffmpeg 8 lets the frame's own (unknown) primaries and transfer override those options, so only tagging the frames makes them stick.

## capture_args

```rust
fn capture_args(encoder: &str, size: (u32, u32), fps: f64, vfr: bool) -> Vec<String>
```

Everything `spawn` passes to ffmpeg except the output path: raw BGRA on stdin (stamped by the wall clock when `vfr`, by `fps` otherwise), `BT709`, the rate control for `encoder`, and `+hybrid_fragmented` with pieces of a second. *Why pieces:* the file can be read up to its last piece if the recording is cut off, and ffmpeg turns it into an ordinary MP4 when it ends. Pure, so it can be tested without a process.

### Behaviors

- `every_recording_is_converted_and_tagged_as_bt709`
- `a_live_recording_is_stamped_by_the_clock_and_never_resampled`

## prewarm

```rust
pub fn prewarm()
```

Forces the hardware encoder probe to run on the calling thread so the result is cached before the first recording. Also confirms the ffmpeg binary launches, and appends a one-line diagnostic to `%TEMP%/tcursor-ffmpeg.log` with `encoder=<name> ffmpeg_runs=<Ok/Err>`. Capped since the cleanup of 2026-09-15: once the file is past 64 KB it is truncated before the line is written, so the one line per launch (plus the startup line `lib.rs` writes) can never grow it without bound. If the log file cannot be opened, the diagnostic is silently skipped. Subsequent calls are free because `OnceLock::get_or_init` returns the cached value immediately.

### Implementation

1. Call `h264_encoder()`, which runs `probe_encoder` for each candidate in order. *Why on a background thread (as the caller in `lib.rs` does):* the first ffmpeg launch takes ~100 ms while the OS scans the bundled binary; running it at startup hides that latency behind app boot so the first recording's `FfmpegFrameSink::new` is fast and audio capture is not delayed.*
2. Run `ffmpeg -version` via `ffcmd`. *Why separately:* `probe_encoder` uses `ffmpeg -f lavfi ...` which may succeed or fail silently if the binary is blocked by AV software; `-version` is a simpler liveness check.*
3. Append the diagnostic to `%TEMP%/tcursor-ffmpeg.log` (truncating first when the file is past 64 KB).

### Returns

`()` - all errors are logged or silently swallowed; `prewarm` is best-effort.

## FfmpegFrameSink::new

```rust
pub fn new(out_path: &str, width: u32, height: u32, fps: u32) -> std::io::Result<Self>
```

Spawns ffmpeg for **game-mode** recording at a fixed CFR `fps` (`-framerate`). Normal recording uses `new_vfr` instead - a fixed rate is correct only when the source is paced to it; for a free-running capture it would mislabel the timing and the file would play sped up.

### Inputs

- `out_path: &str` - Destination MP4 file path. *Why:* written directly by ffmpeg; no intermediate temp file.*
- `width: u32`, `height: u32` - Frame dimensions. *Why:* passed to ffmpeg as `-video_size {width}x{height}` so it knows how to stride the incoming raw bytes.*
- `fps: u32` - Target frame rate. *Why:* passed as `-framerate {fps:.4}` so ffmpeg embeds the correct display rate; also sets the PTS increment for each frame.*

### Returns

`std::io::Result<Self>` - fails if ffmpeg cannot be spawned (binary not found, permission denied, or I/O error opening stdin).

## FfmpegFrameSink::new_vfr

```rust
pub fn new_vfr(out_path: &str, width: u32, height: u32) -> std::io::Result<Self>
```

Spawns ffmpeg for **normal real-time recording in VFR mode**: each frame is stamped with its real arrival (wall-clock) time instead of a fixed rate, so `video.mp4` plays at true speed even when the capture rate dips below the display refresh.

### Inputs

- `out_path: &str`, `width: u32`, `height: u32` - Same roles as in `new`. No `fps` argument: there is no fixed rate.

### Implementation

Drops `-framerate` and instead passes `-use_wallclock_as_timestamps 1` on the rawvideo input (ffmpeg stamps each frame with the system clock as it reads it from the pipe - and the record loop pushes frames in real time) plus `-fps_mode passthrough` on the output (keep *every* frame with its timestamp, never dropping, so the frame↔`sync.json` index map stays 1:1 and the export - which times frames by `sync.json`, not the file's PTS - is unaffected).

### Returns

`std::io::Result<Self>` - same as `new`.

## FfmpegFrameSink::push

```rust
fn push(&mut self, f: &Frame) -> std::io::Result<bool>
```

Writes `f.bgra` to ffmpeg's stdin, or skips it if the dimensions don't match this session's fixed pipe size.

### Inputs

- `f: &Frame` - The frame to encode. *Why `&Frame` rather than owned:* the caller (encoder loop) may need to keep the frame for other purposes; the sink only needs to read the bytes.*

### Implementation

1. Get a mutable reference to `child.stdin` via `.as_mut().expect(...)`. *Why `expect`:* `stdin` is `Some` from construction until `finish` takes it; panicking here indicates a programming error.*
2. Delegate to `write_or_skip(stdin, f, (self.width, self.height), &mut self.warned)`, which writes (returning `Ok(true)`) on a dimension match and skips (logging once, returning `Ok(false)`) on a mismatch - see `write_or_skip` above for why a mismatch is skipped rather than written, and why the caller must check this bool before counting the frame.

### Returns

`std::io::Result<bool>` - fails if ffmpeg exited early and the stdin pipe is broken; otherwise `Ok(true)` for a normal write or `Ok(false)` for a skipped mismatched frame - callers (`RecordingSession::pump_once`, `pacing::emit_due`) only count/timestamp a frame on `Ok(true)`.

## FfmpegFrameSink::finish

```rust
fn finish(mut self: Box<Self>) -> std::io::Result<()>
```

Closes stdin to signal EOF to ffmpeg, then waits for ffmpeg to finish encoding and exit.

### Implementation

1. `drop(self.child.stdin.take())` - closes the stdin pipe. *Why drop explicitly:* ffmpeg exits its encoding loop only when stdin reaches EOF; leaving stdin open would cause `wait()` to block forever.*
2. `self.child.wait()` - blocks until ffmpeg exits. *Why block:* the encoder thread must not return control to the recording session until the MP4 is fully written.*
3. If `status.success()` is false, return `Err` with the exit status in the message.

### Returns

`std::io::Result<()>` - fails if `wait()` returns an OS error, or if ffmpeg exits with a non-zero status (e.g. encoding error, codec not found).
