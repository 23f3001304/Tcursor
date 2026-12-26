# src-tauri/src/session/record/keep/mod.rs

MODULE OVERVIEW: What makes a recording survive a crash or a power cut. While a take runs, everything Stop would write is also written every two seconds, and a locked file in its folder says that it is still being recorded. The next start of TCursor finds a folder whose lock nobody holds and makes the take openable (`session/project/recover.rs`).

The other half is the media files, which stay readable while they grow: the screen is written in pieces (`platform/windows/capture/gpu/encoder.rs`, `encode/ffmpeg_encoder.rs`), the sound files get a correct header every two seconds (`audio/track.rs`), and the webcam file is only ever appended to.

## claim

`Claim`: the locked file. See `claim.md`.

## files

What a take saves and how: `Inputs`, `sync_log`, `save_sync`, `settle`. Stop uses the same functions. See `files.md`.

## keeper

`Keeper`: the thread that saves a running take. See `keeper.md`.
