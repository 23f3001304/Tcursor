# src-tauri/src/ai/director/check/plain.rs

Finds a film that is little more than its window. The whole window on its wallpaper, for most of the time, is what makes a video look like every other one.

## FILM_MS

```rust
const FILM_MS: u32 = 12_000;
```

Shorter videos are not judged.

## MOST

```rust
const MOST: f32 = 0.45;
```

The share of the finished video for which the whole window may just stand there.

## film

Whether the edit is a film and not a tidied recording: it has a scene or a graphic of its own.

## special

The stretches in which something else is seen than the whole window: scenes, zooms, graphics that hide it, written texts and effects, depth effects and change-overs. Effects over the whole video do not count.

## alone_ms

How long, in the finished video, none of these is on. Cut time does not count, and what overlaps counts once.

## window_only

```rust
pub fn window_only(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

One line when a film is longer than `FILM_MS` and more than `MOST` of it is only the window.
