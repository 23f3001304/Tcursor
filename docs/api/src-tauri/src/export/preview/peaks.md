# src-tauri/src/export/preview/peaks.rs

How loud each audio track is over time, as numbers the timeline can draw at any zoom. The waveform image from `thumbs.rs` has a fixed width, so it turns to mush when the timeline is zoomed in.

## PER_SEC

```rust
pub const PER_SEC: u32 = 50;
```

Values per second of sound: one for every 20 ms.

## AudioPeaks

```rust
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct AudioPeaks {
    pub per_sec: u32,
    pub peaks: Vec<u8>,
}
```

- `per_sec` - *how many values make a second, so the frontend never has to assume it.*
- `peaks` - *0 is silence, 255 is loud. Value 0 is at the first video frame, the same zero as every region in the document. Empty when the track was not recorded or holds no sound.*

## audio_peaks

```rust
#[tauri::command]
pub async fn audio_peaks(folder: String, which: String) -> Result<AudioPeaks, String>
```

Tauri IPC command. `which` is `"mic"` or `"system"`. Runs `audio_peaks_blocking` off the main thread, because the first call reads the whole WAV.

### Used by

- `src/shared/ipc/media.ts` - `audioPeaks`.

## audio_peaks_blocking

```rust
pub(crate) fn audio_peaks_blocking(folder: String, which: String) -> Result<AudioPeaks, String>
```

The body of the command, called directly by `preprocess::rest` so the values are usually ready before the editor asks.

1. `thumbs::track_wav` finds the file. A missing or header-only WAV gives an empty list, not an error.
2. `track_peaks` reads the values, or makes them once and keeps them in `peaks1_<which>.bin`.
3. `on_clip_clock` moves them by `thumbs::preview_audio_shifts`. *Why the file is not already moved:* the microphone offset is a setting that can change, and moving a few thousand bytes costs nothing.

## track_peaks

```rust
fn track_peaks(paths: &ProjectPaths, wav: &Path, which: &str) -> Result<Vec<u8>, String>
```

The values on the clock of the WAV, one byte each. Made under `generate_once` and written to a `tmp_sibling` first, like every other cached file here. The name starts with `FORMAT` (`peaks1`): raise the number whenever the values mean something else, and old files are left alone.

## slice_peaks

```rust
fn slice_peaks(wav: &Path) -> Result<Vec<f32>, String>
```

The highest sample in every 20 ms, 0 to 1, over all channels. Reads the WAV as a stream, so an hour of sound never sits in memory. Takes whole-number samples of any depth and 32-bit float. A file cut off in the middle gives what it has.

## levels

```rust
fn levels(slices: &[f32]) -> Vec<u8>
```

Turns samples into heights that look right for a quiet microphone as well as a loud one.

- **Background:** twice the 10th percentile, kept between `SILENCE` (0.002) and `LOUDEST_NOISE` (0.03). *Why the upper limit:* music has no quiet part, and without it the music itself would be taken for background and drawn flat.
- **Loud:** the 90th percentile of the slices above the background. *Why not the highest one:* a single knock on the desk would flatten the whole track. *Why only those above the background:* someone who speaks for a tenth of the recording should still be drawn at full height.
- **Bottom and top:** the bottom is the background, but never more than a tenth of loud. The top is loud, but at least `QUIETEST_TOP` (0.02), so a track with nothing but hiss is not blown up into speech.
- **Curve:** the position between bottom and top to the power of 0.6, which lifts soft speech without lifting silence.

A track with nothing above the background is all zeros.

## on_clip_clock

```rust
fn on_clip_clock(peaks: Vec<u8>, shift_ms: i64, clip_ms: u32) -> Vec<u8>
```

Moves the values so the first one sits at the first video frame: sound from before it is cut off, a track that started later gets zeros in front, and anything past the end of the recording is dropped. The shift is rounded to whole values, so the drawing is at most 10 ms off.
