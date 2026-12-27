# src-tauri/src/platform/windows/capture/gpu/rig.rs

Test only. Drives the real capture handler and GPU encoder with frames made by the test, with a clock set by hand. Tests that need it skip when there is no Direct3D 11 hardware device.

## HandClock

A `Clock` in milliseconds that only moves when told to.

## Rig

```rust
pub struct Rig { pub cap: Cap, pub clock: Arc<HandClock>, pub totals: Arc<PauseTotals>, pub paused: Arc<AtomicBool>, pub frame_ts: FrameTimes, pub ended: Arc<Mutex<Vec<String>>>, pub path: PathBuf, pub sizes: Arc<Mutex<Vec<(u64, u32, u32)>>> }
```

A capture handler writing to `path`. `ended` collects the reasons the capture gave for stopping, `sizes` the size changes it reported (time, width, height).

## RED

Pure red in BGRA.

## BLUE

Pure blue in BGRA.

## Rig::new

A rig writing to a fresh temporary file named after `name`, at 60 fps. `None` without a device.

## Rig::at

The same for a given path.

## Rig::watched

The same with a given `SendWatch`, for tests of a stuck encoder.

## Rig::at_ms

Sets the clock.

## Rig::show

Sends one frame of a single colour at time `ms`.

## Rig::show_pixels

Sends one BGRA frame at time `ms`.

## Rig::recorder

Turns the rig into a `GpuRecorder` with an idle capture thread.

## Rig::streaming

A `GpuRecorder` whose thread sends noise frames 17 ms of clock apart until stopped, with the send watch running.

## first_row

Two rows of RGB pixels from `y`, for every frame of a video, decoded with ffmpeg.

## pixels

Each frame of a video scaled down to one RGB pixel.
