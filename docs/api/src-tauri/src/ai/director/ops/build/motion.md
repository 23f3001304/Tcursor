# src-tauri/src/ai/director/ops/build/motion.rs

Zooms, layouts and webcam moves.

## ms

Seconds of a movement in milliseconds.

## FEELS

How a zoom can move: `calm`, `quick` or `slow`.

## DRIFT

The curve of a slow zoom, which goes on moving nearly all the time.

## RESTS

How long a calm or quick zoom should stand still at the least. In a short stay both ways are made quicker for it.

## feel

Seconds in, seconds out and the curve for a feeling.

## aim

Where a zoom looks and how close: the framing for `on`, a place, or the pointer. `on` together with `scale` or `at` is refused, and so is a part that fills nearly the whole picture.

## zoom

A new zoom. Refused when it does not say where, and when its time is too short to move in and out again; the refusal says how long it has to be.

Refused on a scene, where the camera belongs to the graphic (`view`).

## zoom_change

Changes a zoom.

## layout

```rust
pub fn layout(a: &Args, f: &Facts) -> Ops
```

A stretch with another layout. Refused on a scene, which shows no window.

## layout_change

Changes one.

## camera

A place for the webcam from a moment on. A quarter of the screen high unless it says so.

## camera_change

Changes one.
