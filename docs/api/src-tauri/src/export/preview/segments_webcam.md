# src-tauri/src/export/preview/segments_webcam.rs

Merge a take's webcam segments back into the single `webcam.webm` the editor's stage and the export's `WebcamPipe` already read (mid-take source switching, 2026-09-14). A camera switch writes `webcam_2.webm`, `webcam_3.webm`... beside the first file (`session::record::webcam_segments`); this runs once, from `preprocess::essential`, before the editor opens, so nothing downstream ever learns a second camera existed. A take whose camera began with the recording and was never switched is left alone. A take that was joined with wrong lengths before (the raw files store none) is joined again from the originals in `segments/` when it is next opened.

## Part

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct Part { pub file: String, pub start_ms: u64, pub dur_ms: u64, pub w: u32, pub h: u32 }
```

One segment as the merge sees it: the file, where it starts on the recording clock, how long it actually ran (`ffio::length_ms`), and its pixel size.

Every part starts at the moment its own recorder began, which `mark_webcam_segment` stamped. A take from before the first file was marked has no stamp for it, and starts at 0.

## gaps

```rust
pub fn gaps(parts: &[Part]) -> Vec<u64>
```

The gap (ms) in front of each part.

### Returns

A vector the same length as `parts`. Element 0 is always `0`; element k is how long the camera was dark between part k-1 ending and part k starting - the device teardown and setup, typically 100 to 300 ms.

Saturating: a stamp that lands INSIDE the previous segment (a chunk still flushing when the switch was marked) closes the gap to zero rather than going negative, and the running end is `max(start, previous end) + dur` so the segment after that one is still placed after both instead of being re-overlapped.

### Behaviors (pinned by `segments_webcam_tests.rs`)

- `a_gap_is_the_dark_stretch_between_one_segment_ending_and_the_next_starting`.
- `a_stamp_inside_the_previous_segment_closes_the_gap_instead_of_going_negative`.

## merge_args

```rust
pub fn merge_args(parts: &[Part], out: &Path) -> Option<Vec<String>>
```

The whole ffmpeg argument list for the merge. Pure, so the filter graph is unit-tested without shelling out.

### Returns

`None` when there is nothing to merge (fewer than two parts) - the caller then leaves the take exactly as it is.

Otherwise one `ffmpeg` invocation: every part as an `-i` input in order, then a `filter_complex` that

- scales and pads each part into the FIRST part's size (`scale=W:H:force_original_aspect_ratio=decrease,pad=W:H:(ow-iw)/2:(oh-ih)/2`), because a second camera is routinely another resolution and `concat` demands one size;
- when the first part starts after 0, holds its first picture from the start of the take (`tpad` clone);
- normalises every part to `MERGE_FPS` (30), `setsar=1` and `yuv420p`, which `concat` also demands;
- inserts a `color=c=black:size=WxH:rate=30:duration=<gap>` source before any part with a gap in front of it, so the merged file's timeline still matches the take's;
- `concat`s the lot in chronological order into `[out]`.

Output is VP9 (`libvpx-vp9`, `-b:v 0 -crf 32 -row-mt 1 -deadline realtime -cpu-used 6`) with `-an`: the webcam stream is video-only (the preview asks `getUserMedia` for video), and the `realtime` deadline keeps a Stop the user is waiting on short.

### Behaviors (pinned by `segments_webcam_tests.rs`)

- `one_segment_alone_has_nothing_to_merge`: one part, and zero parts, both give `None`.
- `two_segments_with_a_gap_and_a_size_mismatch_pad_into_the_first_segments_size`: both inputs in order, a black source at the first segment's size for the hole, `[v0][g1][v1]concat=n=3`, the 1280x720 camera fitted into 640x480 rather than stretched, VP9 out, the given output path last.
- `back_to_back_segments_need_no_black_at_all`: no `color` source and `concat=n=2` when the stamps line up.

## parts_in

```rust
fn parts_in(folder: &Path, sync: &SyncLog) -> Vec<Part>
```

The webcam files of `folder` as parts: `webcam.webm` first (at its own stamp, or 0), then the other segments. A file that cannot be probed is left out. Lengths come from `ffio::length_ms`.

## whole_ms

```rust
fn whole_ms(parts: &[Part]) -> u64
```

The length the joined file should have: each part starts at its stamp or where the one before ended.

## merge_webcam_segments

```rust
pub fn merge_webcam_segments(paths: &ProjectPaths, sync: &SyncLog) -> Result<(), String>
```

Replace `webcam.webm` with every segment merged in order.

### Inputs

- `paths` - the project, for `webcam()` and the folder the extra segments sit in.
- `sync` - the take's `sync.json`; only `webcam_segments` is read.

### Returns

`Ok(())` without doing anything when `sync.webcam_segments` is empty, when no file can be probed, or when there is one part that starts less than `LEAST_LEAD_MS` (20 ms) in.

Otherwise the parts are merged into a `tmp_sibling` of `webcam.webm`, the originals are moved into `segments/`, and the temp file is renamed over `webcam.webm`. When the originals are already in `segments/`, `join_again` checks the joined file instead.

- *Why a temp sibling and a rename:* no reader ever sees a half-written `webcam.webm`.
- *Why the originals are kept:* a bad merge never destroys a take's camera track, and it can be redone.
- *Why an unprobeable segment is skipped:* a take that lost one camera file should still get the rest of its camera.

### Behaviors (pinned by `segments_webcam_tests.rs`)

- `a_take_without_a_switch_is_untouched`: an empty segment list leaves the file byte-for-byte.
- `two_real_segments_merge_into_one_file_whose_duration_includes_the_gap` (guarded by `ffmpeg_present()`, skipped with a note when there is no ffmpeg on PATH): two generated 0.5s clips at different sizes with a 0.5s hole between them merge into one ~1.5s file at the first segment's size, with both originals under `segments/` and the extra one gone from the project root.

### Behaviors (pinned by `segments_webcam_raw_tests.rs`)

- Raw files, which store no length, are joined with the length their pictures really have.
- A first camera that began late is shown late, with its picture count unchanged, and only once.
- A file joined with wrong lengths is made again from the originals.

### Used by

- `export::preview::preprocess::essential`, before the proxy, alongside `merge_mic_segments`.

## join_again

```rust
fn join_again(out: &Path, parts: &[Part]) -> Result<(), String>
```

Merges the kept originals again when the joined file is more than `OFF_MS` (1000 ms) longer or shorter than `whole_ms`, which means it was made from wrong lengths.

## run

```rust
fn run(parts: &[Part], tmp: &Path) -> Result<(), String>
```

Runs ffmpeg with `merge_args`, or `lead_args` for a single part. A failed run removes the temp file.

## lead_args

```rust
fn lead_args(part: &Part, out: &Path) -> Vec<String>
```

For one camera that started late: a stream copy that moves every picture but the first later by the lead, without encoding again.
