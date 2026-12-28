# src-tauri/src/export/pipeline/audio_mux.rs

Makes the exported video's sound from the recorded microphone and system audio, then joins it to the silent video as `final.<ext>` (`<ext>` from the export's `Format`). Handles all four audio combinations (both tracks, one track, no tracks), applies per-track A/V sync offsets, applies per-track volume gain before muxing, caps muxed audio to the (trimmed) video's own duration, and picks the right audio codec for the container.

The sound is made while the frames are drawn (`Sound::start`), so it costs no extra time at the end; `join` then copies both streams into one file without re-encoding.

## Sound

```rust
pub struct Sound<'a> { pub paths: &'a ProjectPaths, pub format: Format, pub mic_shift_ms: i64, pub sys_shift_ms: i64, pub mic_vol: f32, pub sys_vol: f32, pub out_dur_ms: u64, pub segs: &'a [AudioSeg], pub film: Option<&'a Path> }
```

What the sound is made from.

- `mic_shift_ms`, `sys_shift_ms` - each track's offset against video frame 0; positive delays it, negative trims its start.
- `mic_vol`, `sys_vol` - linear gain, 0..1.5.
- `out_dur_ms` - the video's length; the sound is cut there, or a trimmed video would be followed by the rest of the recording's audio.
- `segs` - the kept ranges, cut and re-timed like the frames (`audio_segments`).
- `film` - the sounds that were added to the film, one file already on its clock (`sound/film/keep.md`). It is mixed in after the cuts. Without it the ffmpeg arguments are what they always were, and with it a film has sound even when nothing was recorded.

## Sound::start

```rust
pub fn start(&self) -> Result<(Option<SoundJob>, Vec<String>)>
```

Starts ffmpeg writing `tmp_export_sound.<ext>` and returns the job with warnings. A track is used when the format carries audio, the file exists and its duration is above zero; an unreadable one is left out with a warning. No track and no added sound give no job.

## SoundJob

```rust
pub struct SoundJob { worker, file }
```

The sound, being made while the pictures are drawn.

## SoundJob::drop

```rust
fn drop(&mut self)
```

Stops ffmpeg and removes the sound file.

## join

```rust
pub fn join(tmp: &Path, sound: Option<SoundJob>, paths: &ProjectPaths, format: Format) -> Result<()>
```

Writes `final.<ext>`. A silent WebM or GIF is renamed over it. Otherwise it waits for the sound if there is one, copies the streams into a sibling part file, renames that over `final.<ext>` and removes `tmp`. An MP4 always takes this way, also without sound, because `+faststart` puts its index in front and a web player can then start before it has the whole file. If that step fails there, for example on a full disk, the picture is renamed over the last export after all. A failure while adding sound removes the part file and leaves the previous export as it was.

## join_args

```rust
fn join_args(tmp: &Path, sound: Option<&Path>, format: Format, out: &Path) -> Vec<OsString>
```

The stream-copy arguments, with the sound as a second input when there is one.

## TOGETHER

```rust
const TOGETHER: &str = ..;
```

The limiter behind the recording and the added sounds. Each is under full by itself, their sum may not be.

## AudioTrack

```rust
struct AudioTrack<'a> { path: &'a Path, shift_ms: i64, vol: f32 }
```

One audio input.

## sound_args

```rust
fn sound_args(tracks: &[AudioTrack], acodec: &str, out_dur_ms: u64, out: &Path, segs: &[AudioSeg], film: Option<&Path>) -> Vec<OsString>
```

The ffmpeg arguments for the sound file: each input with its early start trimmed, each level applied before `amix=normalize=0` (so muting one track leaves the other as recorded), the segment chain when there are cuts, the added sounds with a limiter behind both, the codec and `-t`.

## run_ffmpeg

```rust
fn run_ffmpeg(args: &[OsString]) -> Result<()>
```

Runs ffmpeg to the end; an error carries its stderr ("adding the sound failed").

## level

```rust
fn level(t: &AudioTrack) -> String
```

One track's filter: `volume=<vol>`, preceded by `adelay=<ms>:all=1,` when the track starts late (`shift_ms > 0`). *Why the delay is silence inside the filter and not `-itsoffset`:* `amix` starts every input at the first one's timestamp, so an offset on the second input was ignored (the system sound came in late by the MICROPHONE's shift), and `segment_chain`'s `asetpts=PTS-STARTPTS` dropped the lead altogether.

## replace

```rust
fn replace(from: &Path, final_path: &Path) -> Result<()>
```

Renames a finished file over `final.<ext>`. The error names the file and asks whether a player has it open, which is the usual cause on Windows.

## offset_args

```rust
fn offset_args(shift_ms: i64) -> Vec<std::ffi::OsString>
```

Pure arg list for the same alignment `add_offset` applies (see there for the sign convention): `["-itsoffset", "<secs>"]` if positive, `["-ss", "<secs>"]` if negative, empty if zero. Shared by `add_offset` and `sound_args`.

## add_offset

```rust
pub(crate) fn add_offset(c: &mut Command, shift_ms: i64)
```

Appends the ffmpeg args that align one audio input to the video start. Must be called immediately BEFORE that input's `-i` (ffmpeg applies `-itsoffset`/`-ss` to whichever input follows). Positive `shift_ms` delays the track (`-itsoffset <s>`: the track started early relative to the video); negative trims its lead (`-ss <s>`: the track started late); zero emits nothing.

### Inputs

- `c: &mut Command` - the in-progress `ffmpeg` command being built. *Why mutate in place:* callers interleave this with their own `-i` args per input, so appending onto the shared builder matches the surrounding code better than returning a standalone arg list.
- `shift_ms: i64` - signed offset in milliseconds, same sign convention as `Sound::mic_shift_ms`.

### Returns

Nothing (`()`) - mutates `c` in place.

### Why `pub(crate)`

So `preview::thumbs::ensure_preview_audio` can apply the EXACT same per-track alignment the final render uses when building the editor's mixed preview track (`preview_synced.m4a`), keeping preview playback in sync with the final export instead of drifting by the capture-warmup lead.
