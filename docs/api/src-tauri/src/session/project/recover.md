# src-tauri/src/session/project/recover.rs

Makes takes openable that a crash or a power cut ended.

## mend

```rust
fn mend(paths: &ProjectPaths) -> io::Result<bool>
```

Turns what is left of one take into an ordinary one. `false` when there is nothing to save, an error when it may work at the next start (a full disk, a file another program holds).

1. Reads the last saved `sync.json`. Without it nothing says when the pictures were taken, so the take cannot be opened.
2. `encode::vfr_segments::join_left` cuts the unfinished end off the video and writes it as one ordinary MP4, joining the parts of a paused compatibility recording.
3. Drops the picture times after the end of the video. *Why:* the export builds its clock from them, and would hold the last picture for the missing part.

## interrupted

```rust
pub fn interrupted(base: &Path) -> Vec<String>
```

The takes in `base` that were cut off and can be opened now. A take that is still being recorded is skipped (`Claim::abandoned`). The claim is released once the take is mended or turns out to be empty, and kept after an error, so the next start tries again. No file of the take is ever deleted.

## recover_takes

```rust
#[tauri::command]
pub async fn recover_takes() -> Vec<String>
```

`interrupted` for the folder takes are saved in, on a blocking thread, plus an entry in the list of recordings for each. The recorder calls it once when it opens (`src/hud/pages/useRescued.ts`).

### Behaviors

- `a_take_cut_off_by_a_crash_opens_up_to_its_last_whole_piece`
- `the_parts_of_a_take_that_was_paused_are_joined`
- `a_take_that_ended_before_anything_was_saved_is_left_alone`
- `a_take_that_could_not_be_saved_is_tried_again_at_the_next_start`
- `a_recording_whose_program_is_killed_opens_afterwards` (`platform/windows/capture/gpu/killed_tests.rs`): a second program records, is ended without warning, and at most a second and a half is missing.
