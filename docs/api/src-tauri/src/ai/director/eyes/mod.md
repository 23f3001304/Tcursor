# src-tauri/src/ai/director/eyes/mod.rs

How the AI sees.

## Frame

One picture, blue first, four bytes a pixel.

## flat

A picture of one colour.

## Eyes

```rust
pub trait Eyes: Send {
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String>;
    fn draft(&mut self, doc: &EditDoc, out_ms: u32) -> Result<Frame, String>;
}
```

`recording` is the bare screen at a moment of the recording. `draft` is the finished picture at a moment of the finished video. A trait, so that the tools can be tested without films.

## Eyes::recordings

Several moments of the recording. The real eyes fetch them at the same time.

## Eyes::film

The whole recording in small pictures, one every so often, handed over one by one so that they are never all in memory.

## Eyes::finished

```rust
fn finished(&mut self, _doc: &EditDoc, _at_ms: &[u32], _each: &mut dyn FnMut(u32, Frame))
```

Small pictures of the finished video of a draft at these moments, one after the other. Nothing for eyes that cannot.

## Eyes::read

The words in a picture, line by line.

## Eyes::window

Where the recorded picture lies in the finished one, before any zoom.

## live

The real ones. See `live.md`.

## sheet

Several pictures as one. See `sheet.md`.
