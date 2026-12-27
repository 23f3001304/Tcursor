# src-tauri/src/edit/ops/style.rs

Sets how a whole video looks, in one step (`EditOp::SetStyle`). The director uses it; the editor changes the same settings on its own pages.

## PARTS

The settings that make up the look, with the user's word for each: background, window, pointer, clicks, subtitles, colours and brightness (`light`). Keys, sound, the AI and what the user has kept are no part of it and cannot be reached.

## lay

Lays an object over another one key by key. Anything else takes the place of what was there.

## set

Lays the given changes over the document's settings. What cannot be read leaves everything as it was.

## said

The user's words for the parts that are changed.
