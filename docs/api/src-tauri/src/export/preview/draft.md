# src-tauri/src/export/preview/draft.rs

Draws an edit that is not saved. The AI director looks at its draft through this, and the player and the effect cards draw with it. The picture is the export's own (`compose::composite_from`), so what it sees is what the user will get.

## FPS

The frame rate the draft is drawn for.

## DraftView

One renderer with the edit it shows now.

## open

```rust
pub fn open(paths: &ProjectPaths, doc: &EditDoc, long_edge: u32, system: &dyn SystemPort) -> Result<DraftView>
```

A renderer for this edit, no larger than `long_edge`.

## fits

Whether another edit can be shown without a new renderer. The shape, the pointer's look and the theme are only taken in when one is made; `session.rs` keeps the same list for the saved edit.

## show

Changes the edit, if it is another one.

## size

The size of the pictures.

## without_camera

Draws without the webcam. The effect cards use it.

## window

Where the recorded picture lies at a moment of the finished video, as left, top, width and height from 0 to 1, before any zoom.

## frame

```rust
pub fn frame(&mut self, out_ms: u32) -> Result<Vec<u8>>
```

The picture at a moment of the finished video, blue first, four bytes a pixel.
