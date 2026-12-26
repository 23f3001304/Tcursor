# src-tauri/src/audio/track.rs

One audio source's WAV, kept on the recording clock. Both capture backends write through it, so the microphone and the system sound obey the same three rules: the start stamp has pauses taken out, a stretch in which the device delivered nothing becomes silence of the same length, and a device or disk that fails is reported to the user instead of only to stderr.

## TrackClock

```rust
#[derive(Clone)]
pub struct TrackClock {
    pub clock: Arc<dyn Clock>,
    pub totals: Arc<PauseTotals>,
    pub started: Arc<AtomicU64>,
}
```

What places a track in the take: the take's clock, its pause ledger, and the counter that receives the recording time of the first sample (`0` means nothing heard yet). `started` becomes `sync.json`'s `mic_ms` / `system_ms`, which the export measures against `frames`, so it has to be on the same pause-adjusted clock as `frames`.

## Alarm

```rust
pub struct Alarm { kind: &'static str, notify: Notify, raised: AtomicBool }
```

Tells the user, once per track, that a source stopped. `kind` is the word the message uses ("microphone", "system").

## Alarm::new

```rust
pub fn new(kind: &'static str, notify: Notify) -> Arc<Self>
```

An `Arc` because the sample callback and the stream's error callback both raise it.

## Alarm::raise

```rust
pub fn raise(&self, cause: &dyn std::fmt::Display)
```

Prints every cause, and sends the first one through `notify` (`record-warning`, which the HUD shows). Test: `losing_a_device_is_reported_once_and_names_it`.

## latency_ms

```rust
pub fn latency_ms(info: &cpal::InputCallbackInfo) -> u64
```

How long before the callback its first sample was captured, from cpal's timestamp pair; zero when the backend reports none.

## Track

```rust
pub struct Track { wav: WavWriter, time: TrackClock, rate: u64, channels: u64, written: u64, end_ms: u64, flushed_ms: u64 }
```

- `written: u64` - sample frames in the file so far, silence included.
- `end_ms: u64` - the recording time at which the last block (or silence) ended. The next block is compared with this.
- `flushed_ms: u64` - when the file was last made a complete one (`FLUSH_MS`, 2 s).

## Track::create

```rust
pub fn create(path: &str, rate: u32, channels: u16, time: TrackClock) -> std::io::Result<Self>
```

Creates the WAV. Nothing is stamped until the first block arrives.

## Track::stamp

```rust
fn stamp(&self, latency_ms: u64) -> u64
```

The recording time of something captured `latency_ms` ago, never `0` (that value means "not started"). A latency over `MAX_LATENCY_MS` (500 ms) is a driver reporting nonsense and is treated as zero. Test: `nonsense_device_latency_is_ignored`.

## Track::silence_until

```rust
fn silence_until(&mut self, at_ms: u64) -> std::io::Result<()>
```

Pads the file with silence up to `at_ms`. The length comes from the whole track (`at_ms - started` against `written`), not from the gap alone, so small rounding errors are taken up at every gap instead of adding up.

## Track::write

```rust
pub fn write(&mut self, latency_ms: u64, samples: &[i16]) -> std::io::Result<()>
```

Appends one block. The first block stamps `started`. A later block that begins more than `GAP_MS` (40 ms) after the previous one ended is preceded by silence.

*Why:* WASAPI loopback calls back only while something is playing. The blocks used to be written end to end, so every quiet stretch was cut out of `system.wav` and everything after it played early, by seconds in a take where the sound came and went. A dropout on a microphone did the same to the voice. *Why 40 ms:* device timestamps jitter by a few milliseconds and that must not insert anything.

A pause inserts nothing, because the stamps of the blocks around it already have the pause taken out.

### Behaviors

- `sound_after_a_quiet_stretch_stays_where_it_was_heard`
- `a_block_that_arrives_a_little_late_adds_nothing`
- `a_pause_is_not_filled_with_silence`
- `a_track_that_first_hears_something_after_a_pause_starts_on_the_recording_clock`

## Track::keep_up

```rust
pub fn keep_up(&mut self) -> std::io::Result<()>
```

Called every `LEVEL_POLL_MS` by the thread that owns the stream. Once a source has been quiet for a second (`QUIET_MS`) it writes the silence as it happens, staying half a second behind so a block already on its way still fits. *Why not leave it all to the next `write`:* ten quiet minutes would then be written inside one audio callback, and the driver's buffer would overflow and lose the start of the sound that ended the silence. Test: `a_long_silence_is_written_while_it_happens`.

Every two seconds it also calls `WavWriter::flush`, so the file has a correct header while it grows. *Why:* a WAV says its length at the start. Without this a recording that was cut off had sound in the file that nothing could read. Test: `the_sound_so_far_is_a_whole_file_while_it_is_recorded`.

## Track::finalize

```rust
pub fn finalize(self) -> std::io::Result<()>
```

`WavWriter::finalize`.
