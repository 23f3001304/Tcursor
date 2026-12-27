# src-tauri/src/ai/director/ops/build/style/mod.rs

The op `style`: ground, window, webcam, pointer, clicks, subtitles and colours of the whole video.

## LAYOUTS

All layouts, because room and corner of the window are the same in each.

## named

Puts what was given under the name the settings have for it.

## ground

One of a colour, a gradient or a paper.

## pointer

The pointer. Giving a set or a size also shows it.

## subtitles

The captions. A size in words puts back a size in numbers, and a mark colour switches the marking on.

## clicks

What a click does. Choosing a kind switches it on.

## style

Builds one `EditOp::SetStyle`. Refused without any part, with a paper or a pointer set that does not exist, and with a webcam part when there is no webcam. `window.light` and `webcam.light` go into `light` of the settings, as `window` and `camera`, not into the appearance of the layouts.
