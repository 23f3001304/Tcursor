# src-tauri/src/sound/film/time/clock.rs

From a moment of the recording to its moment in the film.

## Part

```rust
struct Part {
    from: f64,
    to: f64,
    factor: f64,
    at: f64,
    secs: f64,
}
```

One kept stretch.

## Part::of

```rust
fn of(&self, t: f64) -> f64
```

Where a moment inside it lies.

## FilmClock

```rust
pub struct FilmClock {
    parts: Vec<Part>,
}
```

All kept stretches. It counts the pictures that the export writes, so sound and picture stay together over any number of cuts.

## FilmClock::of

```rust
pub fn of(map: &TimeMap, fps: u64) -> Self
```

The clock of a film with so many pictures a second.

## FilmClock::secs

```rust
pub fn secs(&self) -> f64
```

How long the film is.

## FilmClock::places

```rust
pub fn places(&self, ms: u32) -> Vec<f64>
```

Every place where a moment is shown. A moment right beside a cut still belongs to it, one further inside a cut is nowhere.

## FilmClock::spans

```rust
pub fn spans(&self, start_ms: u32, end_ms: u32) -> Vec<(f64, f64)>
```

The stretches of film that show a part of the recording.
