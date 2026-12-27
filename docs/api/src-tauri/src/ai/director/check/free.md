# src-tauri/src/ai/director/check/free.rs

What can go wrong with a free text in particular: unreadable, outside the picture, or hiding clicks. Texts on looks for the whole video are not checked.

## said

The words without the `*` signs.

## hard_to_read

```rust
pub fn hard_to_read(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Texts whose letters stand still and clear for less time than reading them takes. Letters that are flying, blurred or half gone do not count, however long the block is, and time is that of the finished video.

## out_of_the_picture

Texts whose box at rest leaves the picture. Texts with a written effect are skipped, because an effect may bend or repeat words past the edge on purpose.

## covering

Texts with a flat ground (`behind.tone`), and graphics whose ground covers the whole picture (`behind.much` of 1), that lie over a shown click, which the viewer then never sees. Looks for the whole video are not checked.

## OVER

From how much of the smaller box two texts over each other are told.

## GLIMPSE_MS

From how long they are told. A shorter time is not noticed.

## stands

The box of a text at rest in the finished picture. One that holds on to the window is measured on it.

## over_each_other

```rust
pub fn over_each_other(w: &mut Workspace, clock: &Clock) -> Vec<String>
```

One line for every two texts that are on at the same time in the same place, with the one that should end earlier. A tenth of a second of the recording is enough where it is slowed down for an end title, and the AI sees no picture of it by itself. Texts with a flat ground or a written effect are left out.
