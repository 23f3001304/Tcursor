# src-tauri/src/sound/film/mix/speech.rs

Finds where somebody speaks, from the microphone track itself.

## PER_SEC

```rust
pub const PER_SEC: usize = 100;
```

So many values a second.

## Speech

```rust
pub struct Speech {
    pub spans: Vec<(f64, f64)>,
    pub loud: f32,
}
```

The stretches with speech on the clock of the film, and how loud the voice is.

## read

```rust
fn read(wav: &Path) -> Option<(Vec<f32>, u32)>
```

Reads a WAV file as one channel.

## levels

```rust
pub(crate) fn levels(x: &[f32], rate: u32) -> Vec<f32>
```

How loud each hundredth of a second is, without the rumble of a table.

## words

```rust
fn words(level: &[f32]) -> Vec<(usize, usize)>
```

The stretches that are speech: clearly over the quiet of the room, and loud for long enough. A click or a key is neither.

## Speech::of

```rust
pub fn of(wav: &Path, shift_ms: i64, volume: f32, clock: &FilmClock) -> Speech
```

The speech of a microphone track. None when it is turned off.

## Speech::curve

```rust
pub fn curve(&self, secs: f64) -> Vec<f32>
```

How far the music is out of the way, a hundred times a second. It goes down before the first word, stays down between two sentences, and comes back slowly.

## Speech::with

```rust
pub fn with(self, own: &Said, p: &Placed) -> Speech
```

The same with what was said for the film.

## joined

```rust
fn joined(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)>
```

Stretches that touch or overlap made into one.
