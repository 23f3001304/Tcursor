# src-tauri/src/platform/windows/capture/gpu/restart.rs

Moving a running GPU-native capture onto another display (or window) mid-take, without the recorded file learning that it happened - the recorder half of `switch_display` (2026-09-14, `docs/superpowers/specs/2026-09-14-mid-take-source-switching-design.md`).

The encoder is the thing that must NOT restart. `video.mp4` is one H.264 stream at one size with one PTS timeline, and the export decodes it against one `sync.json`; a second encoder would mean a second file, a second size and a second clock. So a switch stops the WGC capture, lifts the open `Encoder`, the size it was built for and the recording clock out of the dying `Cap`, and hands all three to a fresh capture on the new target as an `EncoderSeed`. Frames from the new display are then just a size change, which `gpu::fit` / `frame_fit::letterbox` already fits into the canvas - the same path a resized window takes, and the reason a 16:10 laptop panel switched into a 16:9 take arrives with thin black bars rather than a distortion or a stopped recording.

## EncoderSeed

```rust
pub struct EncoderSeed {
    pub encoder: Encoder,
    pub dims: (u32, u32),
    pub pause_clock: PauseClock,
}
```

The running encode, lifted out of one capture so the next one can continue it. Travels to the replacement capture inside `gpu::frames::CapFlags::seed` and is consumed by `Cap::new`.

- `encoder` - still open, still holding `video.mp4`: nothing calls `finish()` across the switch, which is what keeps the take one file.
- `dims` - the size the encoder was built for, i.e. the take's canvas. It never changes again for the life of the take; the new display's frames are fitted into it.
- `pause_clock` - the recording clock. Carried, not rebuilt, so three things continue rather than restarting: the PTS base (`PauseClock` rebases the encoder PTS onto the first ENCODED frame, and that frame is on the old display), the monotonic `last_ms` check that rejects a non-increasing PTS, and `sync.json`'s own timeline. A fresh clock here would hand the encoder a PTS of 0 mid-file.

## Cap::take_seed

```rust
pub(super) fn take_seed(&mut self) -> (EncoderSpec, Option<EncoderSeed>)
```

Gives up the encode: marks the handler as handed over and moves the encoder, its size and the recording clock out of it.

Returns the `EncoderSpec` as well as the seed, because a switch made before the very first frame of the take has no encoder yet (`Cap` builds it from the first real frame's size) - the seed is then `None` and the replacement capture has to build one itself from that spec, which carries the fps and the output path. This is the ordinary case for a user who picks the wrong display and corrects it immediately.

### Implementation

1. Set `done`, so a frame still on its way is ignored, and `handed_over`, which `Cap::on_closed` reads: the encoder now belongs to the replacement capture, so if the OS happens to close the old item on the way out, that handler must NOT fire `ended(CAPTURE_CLOSED)` and stop a recording which is still running on the other display.
2. Clone the `EncoderSpec` and copy `enc_dims`.
3. `std::mem::replace` the `PauseClock` with a fresh one over the same `PauseTotals`. *Why a replace and not a move:* the handler stays alive until its capture thread exits and must remain a valid `Cap` until then.
4. `take` the encoder; `map` it into an `EncoderSeed` with the dims and the real clock.

## GpuRecorder::restart

```rust
pub fn restart(self, mut cfg: GpuStart, target_id: Option<&str>) -> anyhow::Result<Self>
```

Stops this capture and starts a new one on `target_id`, feeding the SAME encoder. `cfg.on_size` goes into the new `CapFlags`, so the replacement capture reports its true size. `frame_ts` and `watch` are the same `Arc`s throughout, so the new capture appends to the timestamp list and `sync.json` describes one continuous take.

Consumes `self`, so on any failure the take has no capture left. The caller, `capture::VideoSink::switch`, keeps the take: it grabs `frame_times()` first and leaves `VideoSink::Dead` holding it. The encoder is finalized on every failure path, by `finish()` when the stop fails and by `Encoder::drop`, which waits for the file, when the replacement capture fails to start.

### Implementation

1. `control.callback()` for the `Arc<Mutex<Cap>>` BEFORE `stop()` consumes the control handle.
2. `take_seed()` under that lock, which lifts the encode out and disarms the old handler's `on_closed`.
3. `control.stop()` - WM_QUIT plus a join. The crate runs `on_closed` only on an OS-initiated close, never here. A stop failure finalizes the seed and bails, rather than leaving two captures on one encoder.
4. Build `CapFlags` with `seed`, `on_size` and the take's `clock` / `frame_ts` / `paused` / `totals` / `ended`, and hand them to `gpu::record::start_capture`.
