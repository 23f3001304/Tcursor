# src-tauri/src/platform/windows/capture/gpu/record.rs

GPU-native recording: feeds each WGC frame to `gpu/encoder.rs` as a D3D11 surface (no GPU->CPU readback), curing game-capture lag. The recorded `video.mp4` is the raw full-res intermediate the export re-composites; per-frame capture timestamps are collected here for `sync.json`. This is the default recording path (picked by `capture::start_video`); the ffmpeg pipe is the fallback. The frame callback itself lives in `gpu/frames.rs`, and restarting a live capture on another display without disturbing the encoder in `gpu/restart.rs`.

## target_bitrate

```rust
pub(crate) fn target_bitrate(w: u32, h: u32) -> u32
```

Target H.264 bitrate (bits/s) for the raw recording intermediate at `w`x`h`: `w*h*12` clamped to `[8 Mbps, 80 Mbps]`. Deliberately generous - the export re-encodes this, so compression loss must not be baked into the master - but capped so 4K stays reasonable (~25 Mbps at 1080p; the 80 Mbps cap binds at 4K).

### Behaviors
- `bitrate_scales_with_pixels_and_clamps`: 1920x1080 -> 24_883_200; 320x240 -> 8_000_000 (min clamp); 3840x2160 -> 80_000_000 (max clamp).

## GpuRecorder

```rust
pub struct GpuRecorder {
    pub(super) control: CaptureControl<Cap, anyhow::Error>,
    pub(super) frame_ts: FrameTimes,
    pub(super) watch: Arc<SendWatch>,
    pub(super) path: String,
}
```

A live GPU-native recording. The WGC capture + MF encode run together on the crate's own thread: the `Cap` handler (`gpu/frames.rs`) owns the `Encoder` and encodes each frame's surface in `on_frame_arrived`, taking the frame's place on the recording clock from a `PauseClock` over the shared `PauseTotals` ledger - which both drops frames while paused AND rebases the encoder's PTS, so `video.mp4`'s own timeline is `sync.json`'s timeline. This struct holds the control handle and the shared per-frame timestamps.

- `frame_ts: FrameTimes` - the same `Arc` the handler pushes into, so the timestamps survive independently of the encoder. *Why that matters:* `stop` can hand them back even when the MP4 finalize fails, which is what lets the stop path still write a truthful `sync.json` (finding M1). The same `Arc` also survives a mid-take display switch (`gpu::restart::GpuRecorder::restart` moves it to the replacement recorder), so the take reads back as one continuous stream.

- `watch: Arc<SendWatch>` / `path: String` - what `stop` needs to tell a slow finish from one that will never end.

The fields are `pub(super)` so `gpu/restart.rs` can take the recorder apart and put a replacement together.

## GpuStart

```rust
pub struct GpuStart {
    pub clock: Arc<dyn Clock>,
    pub paused: Arc<AtomicBool>,
    pub totals: Arc<PauseTotals>,
    pub ended: Notify,
    pub fps: u32,
    pub with_cursor: bool,
    pub on_size: Option<OnSize>,
}
```

Everything `start` and `restart` need that isn't the capture target or the output path, bundled so `start_capture` takes one argument for all of it.

- `totals: Arc<PauseTotals>` - the recorder's pause ledger, the same `Arc` every input tracker holds. *Why:* the C1 fix - the encoded PTS is compressed by this ledger, not by an accumulator of its own.
- `ended: Notify` - called if the OS closes the capture (`CAPTURE_CLOSED`, from `Cap::on_closed`) or the encoder refuses a frame.
- `on_size: Option<OnSize>` - taken into `CapFlags` by `start` and `restart`.

## launch

```rust
fn launch<T: TryIntoCaptureItemWithType + Send + 'static>(item: T, cfg: &GpuStart, flags: CapFlags) -> anyhow::Result<CaptureControl<Cap, anyhow::Error>>
```

Starts one WGC capture of `item` with `flags`, on the crate's own thread. The single place a `Settings` is built: monitors, windows and the primary-display fallback differ only in the item they hand in, and a seeded restart goes through exactly the same call as a cold start, so the cursor setting, the border setting and the minimum-update-interval floor cannot drift apart between the two. It also starts the thread that calls `Cap::beat` every `BEAT`, with a `Weak` so that it ends with the capture. Generic over the item type because `Settings` is - `Monitor` and `Window` share no common type, only the `TryIntoCaptureItemWithType` trait.

## start_capture

```rust
pub(super) fn start_capture(
    cfg: &GpuStart,
    target_id: Option<&str>,
    flags: CapFlags,
) -> anyhow::Result<CaptureControl<Cap, anyhow::Error>>
```

Resolves `target_id` (`window:0x…`, `display:N`, or `None`/unparseable for the primary display) and starts capturing it with `flags`. A display index that no longer resolves falls back to the primary. `flags` is taken by value because a restart's `CapFlags` carries a non-clonable `EncoderSeed`: each branch moves it exactly once and returns.

## GpuRecorder::start

```rust
pub fn start(
    mut cfg: GpuStart,
    target_id: Option<&str>,
    video_path: &str,
) -> anyhow::Result<Self>
```

Starts GPU-native capture and encode of the target to `video_path`, and arms `watch::guard`. Errors, so the caller can fall back to ffmpeg, when the monitor or the capture cannot initialize.

The encoder is NOT built here (`seed: None`, `Cap` builds it from the first real frame); this only allocates the shared `frame_ts` and `SendWatch` and carries the `EncoderSpec`.

## GpuRecorder::frame_times

```rust
pub fn frame_times(&self) -> FrameTimes
```

The frame timestamps collected so far, as the shared `Arc` rather than a snapshot. Used by `capture::VideoSink::switch`, which has to give the recorder up to `restart` and needs something that will still be filled by the old capture's last frames on its way out - a snapshot taken before the restart would silently shorten `sync.json` on the failure path.

## GpuRecorder::ready_for

```rust
pub fn ready_for(&self, target_id: Option<&str>) -> Result<(), String>
```

Whether the running capture may be torn down for a switch to `target_id`: the target must still exist and the encoder must be answering. *Why ask first:* `restart` takes the live capture apart before it opens the next one, so picking a window that had been closed since the list was read ended the video of the whole take. Test: `picking_a_closed_window_leaves_the_live_capture_running`.

## GpuRecorder::stop

```rust
pub fn stop(self) -> VideoStopped
```

Stops capture and finalizes the MP4, inside `watch::finish_or_give_up` so it always comes back: `CaptureControl::stop` posts WM_QUIT and joins the capture thread, then `Cap::close` holds the last frame up to now and finalizes the encoder **explicitly** - the crate does NOT call `on_closed` on a WM_QUIT stop, and dropping the encoder would swallow a tail failure on the unrecoverable master.

Returns a `VideoStopped` rather than a `Result`: the timestamps are handed back in every case, so a failure still leaves the caller able to write `sync.json`, the manifest and the recents entry. `error` is set when the FILE is bad, or when nothing was recorded at all. An encoder that refused a frame mid-take has already been reported through `ended`, and what came before it is a good file that should open.
