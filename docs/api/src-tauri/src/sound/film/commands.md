# src-tauri/src/sound/film/commands.rs

What the editor asks for.

## wave

```rust
fn wave(x: &Stereo) -> Vec<u8>
```

The shape of a sound for the timeline.

## Heard

```rust
pub struct Heard {
    pub path: String,
    pub waves: BTreeMap<String, Vec<u8>>,
}
```

The file to play and the wave of each block.

## map_of

```rust
fn map_of(doc: &EditDoc, paths: &ProjectPaths) -> TimeMap
```

The clock of the project, with its scenes.

## heard

```rust
pub(crate) fn heard(paths: &ProjectPaths) -> Result<Heard, String>
```

Makes both for a project.

## film_sounds

```rust
pub async fn film_sounds(folder: String) -> Result<Heard, String>
```

The command for it.

## Trial

```rust
pub struct Trial {
    kind: String,
    style: String,
    secs: Option<f32>,
    pitch: f32,
    strength: Option<f32>,
    take: u32,
}
```

Something to listen to before it is added.

## tried

```rust
pub(crate) fn tried(t: &Trial) -> Option<Stereo>
```

Makes it. A style plays a short piece with a beginning and an end.

## try_sound

```rust
pub async fn try_sound(trial: Trial) -> Result<tauri::ipc::Response, String>
```

The command for it: a WAV file as bytes, nothing is written.
