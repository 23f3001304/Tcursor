# src-tauri/src/session/record/keep/files.rs

The files a take leaves beside its video and sound. `Keeper` writes them while the take runs and `stop_take` writes them at the end, through the same functions, so a recovered take has the same files as any other.

Every write goes through `process::replace::replace`. An error is logged and the next file is still written.

## Inputs

```rust
pub struct Inputs { pub events: Vec<MouseEvent>, pub actions: Vec<ActionEvent>, pub typing: Vec<u32>, pub cursor: CursorSamples, pub screen: ScreenInfo, pub started_unix_ms: u64 }
```

What the three input streams heard: the pointer, the hotkeys and typing times, and the cursor's shapes and pictures. `screen` and `started_unix_ms` go into `events.json` with them.

## Inputs::save

```rust
pub fn save(self, paths: &ProjectPaths, pictures: usize) -> usize
```

Writes `events.json`, `actions.json`, `typing.json`, `cursor.json` and the `cursor/` folder. `pictures` is how many of the cursor's pictures are on the disk already. It returns how many are now, for the next save. Stop passes 0 and writes them all.

## settle

```rust
pub fn settle(paths: &ProjectPaths)
```

Forces the `.mp4`, `.wav` and `.webm` files of a running take to the disk. *Why:* Windows keeps the newest part of a growing file in memory for a while. A crash of TCursor does not lose that part, a power cut does.

## sync_log

```rust
pub fn sync_log(frames: Vec<u64>, events_ms: u64, mic: &AtomicU64, system: &AtomicU64, segments: &SharedSegments) -> SyncLog
```

Builds `sync.json`'s contents. `mic` and `system` hold 0 until that track heard something, which becomes `None`. The ledger of source switches is copied, not taken, because the take may go on.

## save_sync

```rust
pub fn save_sync(paths: &ProjectPaths, sync: &SyncLog, screen: ScreenInfo)
```

Writes `sync.json` and `project.tcursor`. The manifest always says `preprocessed: false`; the frontend runs `preprocess_project` right after Stop.
