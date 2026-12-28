# src-tauri/src/session/project/blank.rs

A film without a recording. Everything in the app counts on a project having a video, so a new film gets one of an empty second that no clip shows, and begins with one scene.

## SIZE

```rust
const SIZE: [u32; 2] = [1920, 1080];
```

The size of the picture a new film begins with.

## FIRST_MS

```rust
const FIRST_MS: u32 = 5_000;
```

How long its first scene is.

## empty_second

Makes the video with ffmpeg.

## only_a_scene

Puts the first scene into the edit and takes the clip of the empty second out.

## blank

```rust
pub fn blank(folder: &Path) -> Result<(), String>
```

Makes the folder with its video, an event log without events, the manifest and the edit.
