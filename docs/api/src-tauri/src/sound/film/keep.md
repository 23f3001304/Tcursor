# src-tauri/src/sound/film/keep.rs

Makes the file with all added sounds and keeps it in the project's folder. Its name is made of everything that went into it, so the same film is mixed only once, and a changed effect does not make the music again.

## MADE_BY

```rust
const MADE_BY: u32 = 1;
```

Counts up with every change of how anything sounds.

## FilmSound

```rust
pub struct FilmSound<'a> {
    pub sounds: &'a [SoundItem],
    pub clock: &'a FilmClock,
    pub mic_shift_ms: i64,
    pub mic_volume: f32,
}
```

What the mix is made from.

## name

```rust
fn name(kind: &str, of: impl FnOnce(&mut DefaultHasher)) -> String
```

A file name from what went in.

## wav

```rust
pub fn wav<W: std::io::Write + std::io::Seek>(x: &Stereo, to: W) -> Result<(), hound::Error>
```

Writes a sound as 16-bit WAV.

## write

```rust
fn write(x: &Stereo, path: &Path) -> Result<(), String>
```

Writes it to a file, first under another name.

## read

```rust
fn read(path: &Path) -> Option<Stereo>
```

Reads such a file.

## ask

```rust
pub fn ask(m: &Music, p: &Placed, clock: &FilmClock) -> Ask
```

What a block asks of its music: its parts and hits on the clock of the film.

## piece

```rust
fn piece(folder: &Path, ask: &Ask, used: &mut Vec<String>) -> Result<Stereo, String>
```

A piece of music, from its file when it is there.

## said

```rust
fn said(folder: &Path, own: &Said) -> Result<Stereo, String>
```

What was said, from the project or still from the folder of the user. Music goes down under it as it does under the voice of the recording.

## drop_old

```rust
fn drop_old(folder: &Path, kind: &str, used: &[String])
```

Removes all but the last few files of a kind.

## FilmSound::name

```rust
fn name(&self, mic: &Path) -> String
```

The name of the mix.

## FilmSound::one

```rust
pub fn one(&self, folder: &Path, p: &Placed, used: &mut Vec<String>) -> Result<Stereo, String>
```

The sound of one block by itself.

## FilmSound::mix

```rust
fn mix(&self, folder: &Path, mic: &Path, used: &mut Vec<String>) -> Result<Stereo, String>
```

All of them together.

## film_sound

```rust
pub fn film_sound(paths: &ProjectPaths, of: &FilmSound) -> Result<Option<PathBuf>, String>
```

The file for a film, or none when there is nothing to hear.
