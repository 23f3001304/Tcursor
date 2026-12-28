# src-tauri/src/ai/director/check/crowd.rs

Things that fight with each other.

## MOST_AT_ONCE

How many things may ask for the eye at one moment: say a zoom, a circle and a title.

## MOST_CHANGES

How many different ways to change from clip to clip one video may use.

## TOUCH_MS

Overlaps shorter than this do not count.

## span

The time of an effect. One for the whole video never ends.

## blocks

The effects that have a time of their own.

## one_change

Two change-overs at the same time, and which of them shows. All other effects run together, also several of one place.

## moving_words

Words that have to be read while something moves the picture, and two sets of words at the same time.

## two_cameras

A zoom while an effect turns or moves the window.

## too_much

More than `MOST_AT_ONCE` things at a moment. Light, blur and everything that hides something do not count.

## many_changes

Too many kinds of change between clips.

## captioned

```rust
pub fn captioned(doc: &EditDoc) -> Vec<String>
```

Captions that lie over a drawing or an effect which fills the picture. One line for each of those.
