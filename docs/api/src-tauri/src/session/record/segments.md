# src-tauri/src/session/record/segments.rs

The recorder's own ledger of mid-take source switches (2026-09-14, `docs/superpowers/specs/2026-09-14-mid-take-source-switching-design.md`): which extra mic and webcam segments a take produced and which display switches it made. Filled by the `switch_mic`, `mark_webcam_segment` and `switch_display` commands while the take runs, written into `sync.json` at Stop by `keep::files::save_sync`. Shared as an `Arc<Mutex<_>>` so a command can push under its own short lock without holding the recorder's.

## SegmentLog

```rust
#[derive(Default, Clone, Debug)]
pub struct SegmentLog {
    pub mic: Vec<Segment>,
    pub mic_heard: Vec<Arc<AtomicU64>>,
    pub webcam: Vec<Segment>,
    pub displays: Vec<DisplaySwitch>,
}
```

`mic` lists `mic_2.wav`, `mic_3.wav`... and never `mic.wav` (the first segment, which `mic_ms` places); `webcam` the same for `webcam_<n>.webm`. `mic_heard` runs parallel to `mic`: each segment's own `TrackClock::started`.

## SegmentLog::settle_mic

```rust
pub fn settle_mic(&mut self)
```

Moves each switched-in mic's `start_ms` from the moment it was picked to the moment it was first heard. Called at Stop, once the mic thread has been joined. *Why:* opening a device takes from tens to hundreds of milliseconds (a Bluetooth headset longer), and the merge places the segment at `start_ms`, so the new voice ran ahead of the picture by exactly that. A segment that never heard anything keeps the moment it was picked. Test: `a_switched_mic_starts_when_it_was_first_heard_not_when_it_was_picked`.

## SegmentLog::set_display_size

```rust
pub fn set_display_size(&mut self, at_ms: u64, w: u32, h: u32)
```

Corrects the size of the display switch stamped `at_ms` (the last one with that stamp) to what its capture actually delivered - called by `log_sizes` with the replacement capture's first frame size, on the capture thread, under the log's own lock. `export::render::spans` crops the fitted picture by this size, so the estimate `switch_display` records first has to be replaced. An unknown `at_ms` (the switch failed and its record was removed) changes nothing (`a_display_switch_takes_its_capture_s_first_frame_size`).

## SharedSegments

```rust
pub type SharedSegments = Arc<Mutex<SegmentLog>>;
```

## log_sizes

```rust
pub fn log_sizes(log: SharedSegments, target: TargetId, switched_ms: Option<u64>) -> OnSize
```

The `OnSize` hook a capture of `target` reports its frame sizes through. The first size corrects the switch record at `switched_ms` (`set_display_size`); a take's opening capture passes `None` and ignores it. Every later size means the recorded window was resized, and is logged as a `DisplaySwitch` to the same target at that time, so the render crops by the new size.

Tests: `a_window_resized_during_the_take_is_logged_and_its_first_size_is_not`, `a_switch_learns_its_real_size_from_the_first_picture`.

## shared

```rust
pub fn shared() -> SharedSegments
```

A fresh, empty, shared log - one per take (`Running.segments`).

## recording_ms

```rust
pub fn recording_ms(clock: &dyn Clock, totals: &PauseTotals) -> u64
```

Now, on the recording clock: the capture clock with every paused span removed (`PauseTotals::stamp_ms`), the same clock `sync.json`'s frame times, `mic_ms` and every event stream are on, so a segment's `start_ms` lands where the merge expects it.

## next_name

```rust
pub fn next_name(stem: &str, ext: &str, extra_so_far: usize) -> String
```

The next segment's file name for a source: the first extra segment is `_2`, since the unnumbered file is the first segment (`next_name("mic", "wav", 0)` is `mic_2.wav`). Tests: `extra_segments_count_from_two`, `the_log_starts_empty_and_is_shared`.
