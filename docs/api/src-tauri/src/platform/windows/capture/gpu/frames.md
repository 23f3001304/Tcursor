# src-tauri/src/platform/windows/capture/gpu/frames.rs

The WGC frame callback for the GPU-native path: hardware-encode each arriving frame on the GPU (no readback) with a pause-aware PTS, and record its capture time for `sync.json`. `gpu/encoder.rs` is the encoder, `gpu/record.rs` owns the recorder lifecycle, `gpu/restart.rs` the mid-take encoder handover, and the tests live in `frames_tests.rs`.

## EncoderSpec

```rust
#[derive(Clone)]
pub struct EncoderSpec {
    pub fps: u32,
    pub path: String,
}
```

How to build the encoder ONCE the real capture size is known. `GpuRecorder::start` cannot build it: `GetWindowRect` and the monitor dimensions are only an *estimate* of what WGC will deliver, so this carries the settings that do not depend on size and `Cap::on_frame_arrived` supplies the size from the first real frame. `Clone` so `Cap::take_seed` can hand it on to a replacement capture whose predecessor had not built an encoder yet.

## CapFlags

```rust
pub struct CapFlags {
    pub enc: EncoderSpec,
    pub clock: Arc<dyn Clock>,
    pub frame_ts: FrameTimes,
    pub paused: Arc<AtomicBool>,
    pub totals: Arc<PauseTotals>,
    pub ended: Notify,
    pub watch: Arc<SendWatch>,
    pub(super) seed: Option<EncoderSeed>,
    pub(super) on_size: Option<OnSize>,
}
```

Everything `Cap` needs, handed to it through `Settings`' flags slot (the crate constructs the handler itself, on its own thread, so this is the only way in).

- `totals: Arc<PauseTotals>` - the recorder's exact-span pause ledger, shared with every input tracker.
- `ended: Notify` - called when the OS ends the capture (`on_closed`) or the encoder refuses a frame (`fail`).
- `watch: Arc<SendWatch>` (`gpu/watch.rs`) - told about every send, so one that never returns is noticed.
- `seed: Option<EncoderSeed>` (`gpu/restart.rs`) - `Some` only for the replacement capture a mid-take display switch starts: the encoder, the size it was built for and the recording clock of the capture this one takes over from, so `video.mp4` keeps one encoder and one timeline across the switch. `pub(super)` because `EncoderSeed` is, and because nothing outside the `record` group ever builds a `CapFlags`.
- `on_size: Option<OnSize>` - told the frame size (`ports/capture.md`), for a cold start and for a replacement capture.

## Cap

```rust
pub struct Cap {
    pub encoder: Option<Encoder>,
    pub(super) clock: Arc<dyn Clock>,
    frame_ts: FrameTimes,
    pub(super) paused: Arc<AtomicBool>,
    pub(super) pause_clock: PauseClock,
    pub(super) totals: Arc<PauseTotals>,
    pub(super) ended: Notify,
    pub(super) watch: Arc<SendWatch>,
    pub(super) handed_over: bool,
    pub(super) done: bool,
    pub(super) failure: Option<String>,
    pub(super) held: Option<Held>,
    pub(super) gfx: Context<()>,
    pool: Option<Pool>,
    pub(super) enc: EncoderSpec,
    pub(super) enc_dims: (u32, u32),
    fit: FrameFit,
    sizes: SizeWatch,
    on_size: Option<OnSize>,
}
```

The `GraphicsCaptureApiHandler` the crate runs on its capture thread. The `pub(super)` fields are the ones `gpu::restart::Cap::take_seed` moves out when a display switch hands this capture's encode to its replacement.

- `encoder: Option<Encoder>` - `None` until the first frame arrives and gives it a size (or until a `seed` supplies one already built), and `None` again after `stop`, `on_closed` or `take_seed` has taken it. `pub` because `GpuRecorder::stop` reaches through the crate's `callback()` handle to `take` and finalize it.
- `pause_clock: PauseClock` - the frame's place on the recording clock, from the shared ledger. Inherited whole from a `seed`, so the PTS base and the monotonic check continue across a switch instead of restarting at zero mid-file.
- `totals: Arc<PauseTotals>` - the ledger `pause_clock` reads, kept beside it only so `take_seed` can move the real clock out and leave a fresh one in its place: a handler must stay valid until its thread exits.
- `handed_over: bool` - set by `take_seed`. Read by `on_closed`, which must not report the take as ended once the encoder belongs to a capture that is still running on another display.
- `done: bool` - this capture takes no more frames: the OS closed it, the encoder failed, or it handed its encoder on. *Why:* a frame that was already on its way used to find no encoder, open a second one on the same path, and empty the finished `video.mp4` (`a_late_frame_cannot_reopen_a_finished_file`).
- `failure: Option<String>` - why finalizing the file failed, kept for the Stop that follows.
- `held: Option<Held>` (`gpu/hold.rs`) - the last encoded picture, sent again while the screen stands still.
- `gfx: Context<()>` - the capture's D3D device + device context, kept so `pool` and `fit` can allocate on that same device. *Why a `Context<()>` and not two typed fields:* the `windows` crate that names `ID3D11Device`/`ID3D11DeviceContext` here is windows-capture's own (0.61), a different version from this crate's `windows` (0.58), so those two types cannot be written in a field declaration - while `windows_capture::capture::Context<()>` can, and its `pub` fields carry the values with their types inferred. (`gpu/fit.rs`, which *does* have to name them, reaches them through the `wgc_windows` alias of that same 0.61 package.)
- `pool: Option<Pool>` (`gpu/pool.rs`) - the pictures frames are drawn into, made once the size is known.
- `enc_dims: (u32, u32)` - the size the encoder was actually built for, i.e. the first frame's (or the seed's) rounded down to even (H.264 4:2:0 has no odd sizes; an odd 1697x955 window capture used to come out as an odd-sized file whose nv12 frames no longer measured `w*h*3/2` bytes on decode, so the export slid and sheared, 2026-09-14). Every later frame is either exactly this size or is fitted into it.
- `fit: FrameFit` (`gpu/fit.rs`) - the fixed canvas every LATER size is scaled into. Costs nothing until the capture actually resizes: it builds itself on the first mismatched frame.
- `sizes: SizeWatch` (`gpu/size.rs`) / `on_size: Option<OnSize>` - every encoded frame's size goes into `sizes`, and `on_size` is called when it has something to tell.

## Cap::new

```rust
fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error>
```

Builds the handler on the capture thread, from the `CapFlags` the `Settings` carried and the D3D device/context the crate just created.

A COLD start has `seed: None`: no encoder, `enc_dims` of `(0, 0)`, and a fresh `PauseClock` over the shared ledger - `on_frame_arrived` fills all three from the first real frame. A SEEDED start is the replacement capture of a display switch (`gpu/restart.rs`): it inherits that capture's open encoder, the size it was built for and its `PauseClock`, so the PTS base and `sync.json`'s clock carry straight over and no second encoder is ever built.

It first turns on the device's multithread protection. *Why:* Media Foundation reads our textures through this same device on its own thread, after `Encoder::send` has returned, while the capture thread is already copying or fitting the next picture; windows-capture does not protect the device it creates. Without it that pair crashed the process (`0xc0000005`), hung it, or left a take black. Test: `the_capture_and_the_encoder_may_use_the_graphics_device_at_once`.

`FrameFit` is deliberately NOT inherited: it allocates its canvas and its video-processor chain on the capture's own D3D11 device, and a restart creates a new one. The new fit builds itself on the first frame whose size differs from `enc_dims` - which, on a switch to a differently-sized display, is the very first frame.

## record_if_encoded

```rust
fn record_if_encoded(frame_ts: &FrameTimes, sync_ms: u64, encoded: anyhow::Result<()>) -> anyhow::Result<()>
```

Appends `sync_ms` to `frame_ts` only once the frame it describes is actually IN the file. `encoded` is the send's own result, evaluated by the caller *before* this runs, and its error propagates with `frame_ts` untouched.

The ordering IS the guarantee, and it is a named function so it can be tested without WGC or a real encoder. The push used to come first, which was free while a send error also meant `sync.json` was never written at all - M1's salvage ended that, since the session files are now written from whatever was recorded even when the finalize failed. A pre-push would therefore leave a trailing timestamp describing a frame the file does not contain: the frame<->timestamp desync this whole task exists to remove, reintroduced at the very end of a failing take. The legacy path pins the same invariant through `RecordingSession::pump_once`, which only records on `Ok(true)`.

### Behaviors

- `an_encoded_frame_gets_its_timestamp`: an `Ok` send appends `sync_ms`.
- `a_failed_send_leaves_the_timestamps_untouched`: after one successful frame, a failing send returns `Err` and `frame_ts` still holds only the first timestamp.
- `the_encode_error_is_propagated_verbatim`: the send's error reaches the handler unchanged, so `CaptureControl::stop` still propagates it and the stop path still reports the take as failed.

## Cap::on_frame_arrived

```rust
fn on_frame_arrived(&mut self, frame: &mut Frame, ctl: InternalCaptureControl) -> Result<(), Self::Error>
```

Ignores the frame once `done`; otherwise `encode`s it. An error is reported through `fail` before it is returned, because the library ends its thread on it without telling anyone.

## Cap::encode

```rust
fn encode(&mut self, frame: &mut Frame) -> anyhow::Result<()>
```

Encodes one frame, dropping it only when the recording clock or the encoder says it does not belong in the file. It also notes the frame's raw `width()`/`height()` in `sizes`.

### Implementation

1. The FIRST frame of a cold-started capture sets `enc_dims`, rounded down to even. A seeded capture (a display switch) already has it. *Why not from the capture target:* `GetWindowRect` includes the invisible DWM resize margins the WGC surface does not have, so an encoder sized from it mismatched every single frame.
2. Read `clock.now_ms()` and the `paused` flag, and ask `pause_clock.tick`. `None` (paused, or no advance) returns `Ok(())` with nothing recorded and nothing encoded.
3. Take a picture from `pool` and draw the frame into it with `FrameFit::draw`: a plain copy at the same size, otherwise scaled with the aspect preserved, centred, black bars, on the GPU. *Why a fit and not an end or a skip:* a recorded window can be resized mid-take. Only if the fit itself fails is the frame skipped, untimed.
4. `send` it.

## Cap::send

```rust
pub(super) fn send(&mut self, picture: Arc<Picture>, tick: FrameTick) -> anyhow::Result<()>
```

Hands one picture to the encoder at `tick`, inside `watch.sending()`, keeps it as `held`, tells `on_size` any settled size, and records the frame's time through `record_if_encoded`. Used for real frames and for held ones. Without an encoder it calls `Encoder::open`, which takes this picture as the first one.

The time given is `tick.pts_100ns` and not the frame's own, which still contains every paused span, while `sync.json`, the WAVs and the input streams drop them (finding C1).

## Cap::on_closed

```rust
fn on_closed(&mut self) -> Result<(), Self::Error>
```

Runs only when the OS closes the capture (the recorded window closed, the display was unplugged, disabled or slept), NOT on a WM_QUIT stop. `close`s the file, so the MP4 is valid and reaches up to this moment, then calls `ended(CAPTURE_CLOSED)`. Does nothing after `take_seed`: the encoder then belongs to the replacement capture, and reporting the take as ended would stop a recording that is still running on the other display.

*Why the notification matters (finding M2):* without it the video simply ends here while the HUD keeps counting and the mic keeps writing. It is sent even if finalizing failed; that error is returned afterwards and kept in `failure` for the Stop.
