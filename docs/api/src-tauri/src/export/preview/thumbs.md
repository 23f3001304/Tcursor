# src-tauri/src/export/preview/thumbs.rs

Editor-timeline media: cached ffmpeg helpers for the filmstrip thumbnails, the per-source audio waveform images, and a mixed preview-audio track. All mirror `ensure_proxy` (run once, cache by output existence) and wrap their ffmpeg pass in `process::proc::generate_once` (so the post-record preprocessing pass, `export::preview::preprocess::preprocess_project`, and the editor's own lazy `ensure_*` never transcode the same file twice or storm the CPU with concurrent passes right as the editor opens) run via `ffcmd_bg` (below-normal priority, so the one serialized multi-threaded pass yields to the UI instead of freezing it). The recorder's proxy is silent; these give the editor frames to scrub, waveforms to show, and sound to play.

**Off the main thread (Task 41).** All three IPC commands are `async fn`; each wraps a `_blocking` sibling (same body the sync command used to run) in `tauri::async_runtime::spawn_blocking`. Same freeze mechanism `ai::commands` fixed for Task 40: a non-`async` `#[tauri::command] fn` runs INLINE on the thread that received the IPC message (the app's main/UI thread), so a sync version of these would freeze the window for the whole ffmpeg pass - a proxy transcode (`ensure_proxy`, `preview_track.rs`) can run for seconds on a project OPEN. `preprocess::run` calls the `_blocking` functions directly (not the `async` commands) since it already runs off-thread on its own `std::thread::spawn`, outside any `.await` context.

## COUNT_BY_LENGTH

```rust
pub(crate) const COUNT_BY_LENGTH: u32 = 0;
```

The count that means "choose by the length of the recording": one frame every `MS_PER_THUMB` (2 seconds), never fewer than 12 or more than 120. The timeline can be zoomed in, so a fixed handful of frames is not enough. The editor asks with it and `preprocess::rest` pre-renders with it, so the background pass fills the very folder the editor then asks for.

## FILMSTRIP_HEIGHT

```rust
pub(crate) const FILMSTRIP_HEIGHT: u32 = 80;
```

The height the filmstrip is rendered at in the background. It is part of the folder name, so it has to match what the editor asks for.

## thumbs_spec

```rust
pub(crate) fn thumbs_spec(count: u32, height: u32, clip_ms: u32) -> (u32, u32, String)
```

The clamped count, the clamped EVEN height, and the cache dir name the pair owns (`thumbs_<count>_<height>`) - the one place those three are derived, so the ffmpeg args, the collect loop and the cache key can never disagree.

### Inputs (what, and why it is needed)

- `count: u32` - requested thumbnails, clamped 8..120, or `COUNT_BY_LENGTH`. *Why:* a filmstrip needs at least a few tiles, and past ~120 the pass costs more than the strip is worth.
- `height: u32` - requested pixel height, clamped 16..240 and rounded DOWN to even. *Why:* `scale=-2:h` only guarantees an even WIDTH; an odd height leaves the JPEG's 4:2:0 chroma plane half a line short.
- `clip_ms: u32` - the length of the recording, only read for `COUNT_BY_LENGTH`.

### Returns

`(count, height, dir_name)`. The height is part of the dir name (it used to be a hard-coded `64`) so a taller lane re-renders its thumbnails at the size it draws them instead of silently upscaling a cached smaller set. The count in the name is the one that was chosen, so a by-length request and the same number asked for outright share a folder.

## ensure_thumbs

```rust
#[tauri::command]
pub async fn ensure_thumbs(folder: String, count: u32, height: u32) -> Result<Vec<String>, String>
```

Tauri IPC command. `spawn_blocking(ensure_thumbs_blocking)`, `.await`ed, join failure mapped to `Err(String)`.

## LONG_MS

```rust
const LONG_MS: u32 = 60_000;
```

From this length the strip is made from whole pictures only (`-skip_frame nokey`), also when there is no preview copy to read. The recorder stores one every second and the strip shows at most one every two.

## ensure_thumbs_blocking

```rust
pub(crate) fn ensure_thumbs_blocking(folder: String, count: u32, height: u32) -> Result<Vec<String>, String>
```

N evenly-spaced JPEG thumbnails at `height` px for the filmstrip, cached in `folder/thumbs_<count>_<height>/`.

### Inputs (what, and why it is needed)

- `folder: String` - absolute project path. *Why:* locates the proxy/source video and the cache dir.
- `count: u32` / `height: u32` - how many frames (or `COUNT_BY_LENGTH`) and their pixel height, both through `thumbs_spec`. *Why the height:* generating at the drawn height is what keeps a tile from being an upscaled smaller JPEG.

### Returns

`Result<Vec<String>, String>` - exactly `count` paths (the frontend wraps each with `convertFileSrc`). They map evenly onto time: path `i` shows the recording at about `i * length / count`. Errors if the ffmpeg pass fails.

### Implementation

1. If `thumb_0001.jpg` already exists in the cache dir, return the existing files.
2. Else one ffmpeg pass over the re-timed proxy (`preview_720_rt.mp4`, else `video.mp4`): `-vf fps=<count>/<dur_s>,scale=-2:<height> -q:v 4`, with `-skip_frame nokey` when the source is the proxy or the recording is longer than `LONG_MS`. Both carry a keyframe every second, so decoding only those gives the `fps` filter a sample per second to pick from at about half the cost (5.0s -> 2.9s on a 5-minute 1080p60 take) - where `dur_s = edit::seed::true_duration_ms(paths) / 1000` - the recording's TRUE full duration, not `trim.out_ms` (a sub-range once a user actually trims): the filmstrip spans the whole scrubbable timeline regardless of trim. Reading the `_rt` proxy also yields the right thumbnail count - the raw `video.mp4` is sped up, so `fps=count/dur` over it would emit fewer than `count` frames. The `fps` filter repeats a frame where the key frames are further apart than the thumbnails, so the list still maps evenly onto time (`thumbs_map_evenly_onto_time_even_when_key_frames_are_far_apart`).
3. The pictures are written into a sibling folder that is renamed into place when all of them are there. A run that was stopped halfway used to leave a strip that ended early for good, because step 1 took it as finished.
4. The filter may come out a frame short at the end. `fill_to` then repeats the last path, so the list is never shorter than the count and nothing before the end shifts.

## fill_to

```rust
fn fill_to(files: Vec<String>, n: u32) -> Vec<String>
```

The list made exactly `n` long by repeating its last path. An empty list stays empty.

## track_wav

```rust
pub(crate) fn track_wav(paths: &ProjectPaths, which: &str) -> Result<PathBuf, String>
```

The WAV behind a track name, `"mic"` or `"system"`; an error for anything else. Shared by the waveform image and `peaks::audio_peaks`.

## ensure_waveform

```rust
#[tauri::command]
pub async fn ensure_waveform(folder: String, which: String) -> Result<String, String>
```

Tauri IPC command. `spawn_blocking(ensure_waveform_blocking)`, `.await`ed, join failure mapped to `Err(String)`.

## ensure_waveform_blocking

```rust
pub(crate) fn ensure_waveform_blocking(folder: String, which: String) -> Result<String, String>
```

A waveform PNG for one source (`"system"` or `"mic"`), cached as `folder/wf_<which>.png`. An absent WAV, or one that is header-only (`wav_is_empty`: 44 bytes, a source that was on but never delivered a sample, such as a silent loopback), returns `Ok("")` - "no audio", never a render attempt, because `showwavespic` fails on it and until 2026-09-14 that failure took the editor's other lane down with it.

## wav_is_empty

```rust
pub(crate) fn wav_is_empty(wav: &Path) -> bool
```

True for a WAV that holds no samples: nothing past the 44-byte RIFF/fmt/data header (or a file whose metadata cannot be read). Test: `a_header_only_wav_yields_no_waveform_instead_of_an_error`.

### Inputs (what, and why it is needed)

- `folder: String` - absolute project path.
- `which: String` - `"system"` or `"mic"` (else an error). *Why:* selects `paths.system()` / `paths.mic()`.

### Returns

`Result<String, String>` - the waveform PNG path, or `""` when that source wasn't recorded (the track hides). Errors if the render fails.

### Implementation

ffmpeg `dynaudnorm,showwavespic=s=1180x26:colors=#6b6b86:scale=sqrt -frames:v 1` over the wav - `dynaudnorm` normalizes loudness and the `sqrt` scale emphasizes low amplitudes, so a quiet mic shows a visible waveform instead of a flat, invisible line (the export mic is audible regardless). Cached by file existence (the `wf_` prefix invalidates older flat `wave_*` caches); the PNG is written to a `tmp_sibling` and atomically renamed, so a concurrent reader never loads a half-written image.

## ensure_preview_audio

```rust
#[tauri::command]
pub async fn ensure_preview_audio(folder: String) -> Result<String, String>
```

Tauri IPC command. `spawn_blocking(ensure_preview_audio_blocking)`, `.await`ed, join failure mapped to `Err(String)`.

## Track

```rust
struct Track { wav: PathBuf, shift_ms: i64, volume: f32 }
```

One recorded sound and everything the mix does to it.

## preview_tracks

```rust
fn preview_tracks(paths: &ProjectPaths) -> Vec<Track>
```

The microphone and system sound that exist, with their shift (`preview_audio_shifts`) and their volume from the project's settings.

## sound_name

```rust
fn sound_name(tracks: &[Track]) -> String
```

`preview_synced_<hash>.m4a`. The hash covers everything the mix bakes in: which tracks there are, each one's shift and volume, and the size and time of its WAV. The file is reused for as long as it exists, so a changed value has to give a new name. A new name also makes the browser load the new sound instead of the one it has.

## drop_old_sounds

```rust
fn drop_old_sounds(folder: &Path, keep: &str)
```

Deletes the other `preview_synced*` files in the folder, best effort: one that is still being played may refuse and goes next time.

## ensure_preview_audio_blocking

```rust
pub(crate) fn ensure_preview_audio_blocking(folder: String) -> Result<String, String>
```

The mixed microphone and system sound the editor plays (the proxy video is silent), lined up with the video start and at the project's volumes. Cheap when nothing changed.

### Inputs (what, and why it is needed)

- `folder: String` - absolute project path. *Why:* locates `mic.wav` / `system.wav`, the settings and the cached file.

### Returns

`Result<String, String>` - the m4a path, or `""` when neither source exists. **The path changes when the sound offset or a volume changes**, so call it again after saving one of those and play the path it returns.

### Implementation

1. `preview_tracks`; none gives `""`.
2. `mix_sound` into `sound_name` through `generate_once`, so an existing file is returned at once.
3. Read the tracks again. If a setting was saved while ffmpeg ran, the file just made is already out of date and it goes round again; otherwise older files are dropped and the path is returned.

### Behaviors

- `thumbs_sound_tests.rs` - offsets and volumes that change after the first mix, two tracks that both start late, a setting saved during the mix, old files dropped.

*Called by `export::preview::preprocess::preprocess_project` when a take is prepared, and by the `ensure_preview_audio` command.*

## mix_sound

```rust
fn mix_sound(tracks: &[Track], out: &Path) -> Result<(), String>
```

One ffmpeg run: a track that starts early is cut with `-ss` (`audio_mux::add_offset`), one that starts late is delayed with `adelay`, each gets its `volume`, then `amix` with `normalize=0` so recorded levels stay as they are. Written to a `tmp_sibling` and renamed, so nobody reads half a file.

*Why `adelay` and not `-itsoffset`:* `amix` lines its inputs up by their first sample and ignores an input's start time, so two tracks that both start late play too early.

## preview_audio_shifts

```rust
pub(crate) fn preview_audio_shifts(paths: &ProjectPaths) -> (i64, i64)
```

Per-track mic/system shift (ms) to align preview audio to the video's frame 0. It CALLS the same seam the export mux uses (`pipeline::audio_shift_ms`) rather than re-deriving the formula, passing a zero trim: the preview always plays the whole clip, so trim is a playback clamp the frontend applies rather than a mux-time shift, and only the export has a (frame-floored) trim-in to subtract. `peaks::audio_peaks` places its values with the same shifts, so what the timeline draws sits under what is heard.

### Inputs

- `paths: &ProjectPaths` - project folder. *Why:* loads `events.json` and the edit doc to rebuild the same `Timeline` the export uses.

### Returns

`(i64, i64)` - `(mic_shift_ms, sys_shift_ms)`. Each is `track_start - video_start` (`0` if that track wasn't recorded); the mic value additionally adds the user's manual `audio_offset_ms` nudge. Returns `(0, 0)` if `events.json` can't be loaded, so a missing/corrupt event log falls back to unshifted preview audio instead of failing `ensure_preview_audio` outright.

### Implementation

1. Load the event log via `EventLog::load`; return `(0, 0)` on failure.
2. Rebuild the `Timeline` via `build_timeline(paths, &log, 60)` - the same call the exporter makes, at a fixed 60 fallback fps (preview alignment only needs the derived mic/system start offsets, not the true capture rate).
3. `vs` = the timeline's first frame timestamp (`video_start`). `mic = audio_shift_ms(tl.mic_ms, vs, 0) + audio_offset_ms` (from `edit::seed::load_or_seed(paths).settings`); `sys = audio_shift_ms(tl.system_ms, vs, 0)`.
