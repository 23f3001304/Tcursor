# src-tauri/src/ai/director/eyes/live.rs

Eyes on a real project.

## LONG_EDGE

The longest side of a picture, 1920. Enough to read the text of a normal screen, also in a part that is cropped out.

## SMALL

The longest side of the pictures of `film`.

## SMALLEST

```rust
const SMALLEST: u32 = 480;
```

The longer side of the pictures of `finished`, which only show whether something is there and moves.

## view

The renderer for a draft, made anew only when it has to be.

## LiveEyes

Remembers the size of the film and one renderer.

## new

Nothing is opened yet. A run that never looks costs no renderer.

## size

The size of the pictures, asked from the film once.

## frame

One frame of the film through ffmpeg. An empty answer means there was none.

## at

The same, a little earlier when there is no picture at that moment.

## recording

The bare screen. A film often ends a little before its recording does, so it looks 0.2 and then 1 second earlier before it gives up.

## draft

The finished picture, from `export::preview::draft::DraftView`, which draws exactly what the export draws. Before it draws it waits for the shapes of the draft's objects (`shapes.md`). The renderer is kept between pictures and only made anew when the edit changed something that needs it (`DraftView::fits`).

## object

Looks at an object with the models of this computer (`objects/job.md`).

## follow

Has the shapes of these objects found.

## missed

What is still missing in the pictures.
