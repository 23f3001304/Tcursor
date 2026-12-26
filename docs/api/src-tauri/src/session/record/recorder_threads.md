# src-tauri/src/session/record/recorder_threads.rs

Thread-spawning helpers factored out of `recorder.rs` to keep that file under the 200-line cap. Every function here is called from a single site in `recorder.rs`. The two `spawn_*` functions each create `!Send` audio handles on a dedicated thread.

## spawn_mic_thread

```rust
pub fn spawn_mic_thread(
    mic_id: Option<String>,
    mic_path: String,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    time: TrackClock,
    warn: Notify,
    level: Option<Level>,
) -> Option<JoinHandle<()>>
```

Spawns a dedicated thread that owns and drives a `CpalMic` handle. Returns `None` immediately if `mic_id` is `None`.

### Inputs

- `mic_id: Option<String>` - cpal input device name. *Why Option:* `None` short-circuits the function before any thread is created; the caller stores the result directly as `mic_thread`. Mid-take source switching (2026-09-14) reuses exactly that: `switch_mic(None)` is "mic off from here on", and needs no separate path because a `None` here already means no thread, no stream and no file.
- `mic_path: String` - destination for the WAV. `mic.wav` for the take's first segment; `mic_2.wav`, `mic_3.wav`... for each one a `switch_mic` opens after it (`segments::next_name`). *Why String:* moved into the thread closure, where it is passed to `CpalMic::open` as a `&str`.
- `stop: Arc<AtomicBool>` - the shutdown flag for THIS segment's thread, not the take's. *Why its own flag:* the caller passes `Running.mic_stop`, which `switch_mic` sets and then replaces with a fresh one for the next thread, so a mic switch ends the mic thread alone and leaves the take's `stop` (system audio, the video pipeline) untouched. `recorder_stop` sets both. *Why Arc:* the thread loop polls it at 50ms intervals; storing the clone inside the thread ensures the borrow never escapes.
- `paused: Arc<AtomicBool>` - pause flag passed to `CpalMic::open` so the mic stream can gate sample capture. *Why passed at open time:* cpal callbacks run on an OS audio thread; the `Arc` is the only safe channel to communicate pause state into the callback.
- `time: TrackClock` - the take's clock and pause ledger with this SEGMENT's own `started` counter, which receives the recording time of the first sample. `Running.mic_start` for the take's first segment (it becomes `mic_ms`); a fresh one, kept in `SegmentLog::mic_heard`, for each segment a `switch_mic` opens.
- `warn: Notify` - called with `audio_warning("microphone", e)` if the device will not open, and handed on to `CpalMic::open`, which uses it if the device is lost later.
- `level: Option<Level>` - called with this source's peak RMS on every poll wake, feeding the HUD's wave meter. Dropped to `None` when the device did not open, so the meter reads the absence of reports as "not capturing" and can never be told otherwise.

### Returns

`Some(JoinHandle<()>)` on successful thread spawn; `None` if `mic_id` is `None`. A `spawn` failure also produces `None` via `.ok()` (uncommon; indicates OS thread exhaustion).

### Implementation

1. `let id = mic_id?` - short-circuits to `None` if mic is off.
2. Spawn thread named `"mic"`.
3. Inside the thread: create a `LevelSlot` and open `CpalMic` with the device id, path, pause flag, `TrackClock` and that slot. Store the handle, or - on failure - delete any header-only `mic.wav` the aborted open left behind, fire `warn`, and store `None`. *Why store `None` rather than abort:* a mic failure is non-fatal; recording continues without audio. *Why delete the file:* `CpalMic::open` creates the WAV before building the input stream, so a `build_input_stream` failure leaves a zero-sample `mic.wav` that `export::pipeline::timeline` would treat as real audio (`paths.mic().exists()`) and mux at a bogus offset.
4. Run `poll_until_stopped` with the slot and (only if the device opened) `level`.
5. On stop: call `handle.stop()` to flush and close the wav file.

## spawn_system_thread

```rust
pub fn spawn_system_thread(
    loopback: Option<(cpal::Device, cpal::SupportedStreamConfig)>,
    system_path: String,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    time: TrackClock,
    warn: Notify,
    level: Option<Level>,
) -> Option<JoinHandle<()>>
```

Spawns a dedicated thread that owns and drives a `SystemAudio` loopback handle. Whether system audio is on at all is the caller's question - `start_take` only calls this when `TakeSpec::system_audio` is set.

### Inputs

- `loopback: Option<(cpal::Device, cpal::SupportedStreamConfig)>` - the device to open as an input stream, from `SystemAudioPort::loopback_device`. *Why handed in rather than opened here:* the WASAPI trick of opening the default OUTPUT device as an input is the one genuinely non-portable thing about system audio, so it belongs to the platform adapter; everything below - the WAV writer, the level meter, the pause gate - is shared. *Why `Option` rather than refusing to spawn:* `None` is "this platform cannot capture system audio", and the user still asked for it, so the thread starts, `SystemAudio::loopback` reports `"no default output device"`, and the HUD gets the same `record-warning` it has always got. Dropping the thread silently would drop the warning with it.
- `system_path: String` - destination for `system.wav`. *Why String:* moved into the closure.
- `stop: Arc<AtomicBool>` - shared shutdown flag, same semantics as in `spawn_mic_thread`.
- `paused: Arc<AtomicBool>` - pause flag passed to `SystemAudio::loopback` so loopback samples are gated during pause.
- `time: TrackClock` - as in `spawn_mic_thread`, with `Running.system_start` as the counter.
- `warn: Notify` - called with `audio_warning("system", e)` if loopback will not open, and handed on for a loss mid-take.
- `level: Option<Level>` - the system source's own level sink, same handling as `spawn_mic_thread`'s. It is what makes the meter's back stroke real audio rather than decoration.

### Returns

`Some(JoinHandle<()>)` on successful thread spawn; `None` if the spawn fails.

### Implementation

1. Spawn thread named `"system-audio"`.
2. Inside the thread: create a `LevelSlot` and call `SystemAudio::loopback` with it. On success, store the handle. On failure, delete any header-only `system.wav`, fire `warn`, and store `None`. *Why store `None` on error:* same as mic - non-fatal; recording continues without system audio.
3. Run `poll_until_stopped` with the slot and (only if loopback opened) `level`.
4. Call `handle.stop()` to flush and close the wav file. *Why `SystemAudioHandle` is `!Send`:* cpal streams contain platform handles that must be released on the same thread they were created on; owning the handle in the thread that opened it satisfies this invariant.

## audio_warning

```rust
fn audio_warning(kind: &str, e: &impl std::fmt::Display) -> String
```

The `record-warning` reason for an audio input that would not open - the selected mic held exclusively by another app (Teams/Zoom/OBS), or unplugged between the device enumeration that populated the dropdown and pressing Record.

*Why an event at all (finding M3):* the failure used to be an `eprintln!` and nothing else. `start_recording` still returned `Ok`, the HUD showed a perfectly normal recording, and the user discovered the twenty-minute walkthrough had no narration only when the editor opened. The take is still worth having, so this is a warning on the HUD's `err` surface, not a failed start.

### Returns

`"No {kind} audio: that input could not be opened ({e})."` - a complete sentence, because the HUD renders the message as-is.

### Behaviors

- `audio_warning_names_the_input_and_carries_the_cause`: the message contains both the input name and the underlying error text.

## LEVEL_POLL_MS

```rust
pub const LEVEL_POLL_MS: u64 = 50;
```

How often a capture thread wakes, and therefore how often it reports its level. This is the poll interval both audio threads already used to notice `stop`, reused as the meter's feed rate so nothing extra runs during a take. 20 reports a second is a meter, not a stream; the HUD's `useAudioLevels` treats a source with no report for 400ms as no longer capturing.

## poll_until_stopped

```rust
fn poll_until_stopped(
    stop: &AtomicBool,
    slot: &Arc<LevelSlot>,
    level: &Option<Level>,
    keep_up: impl Fn(),
)
```

The `stop`-polling loop both audio threads run, reporting `slot`'s peak on every wake once a `level` sink is attached and calling `keep_up`, which lets a quiet source write its silence (`Track::keep_up`). Shared so the mic and system threads cannot drift apart in either their shutdown latency or their meter cadence.

*Why the emit happens here and not in the audio callback:* the callback runs on a realtime thread, which may not block, allocate or do IPC. It only does a single relaxed `fetch_max` into `LevelSlot`; this loop, which already existed and already sleeps for exactly the right interval, does the emitting.

*Why 50ms and not 2ms:* audio is driven by the cpal callback, not this loop; the loop only needs to keep the handle alive, check for stop, and pace the meter.
