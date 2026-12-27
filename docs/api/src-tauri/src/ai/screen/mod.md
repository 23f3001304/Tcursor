# src-tauri/src/ai/screen/mod.rs

What is on a recorded screen: surfaces, pictures and words, each with its box and its name. The director places zooms, effects and words by it. All of it is worked out on this computer from one frame and the words that Windows reads in it (`platform::read_words`), in about 0.15 s for a full HD frame.

Everything is measured in shares of the recorded picture, 0 to 1.

## Area

A box: left, top, width and height.

## ALL

The whole recorded picture.

## Area::of

From `[x, y, w, h]`.

## Area::to

From the left, top, right and bottom edge.

## Area::right

Its right edge.

## Area::bottom

Its lower edge.

## Area::middle

Its middle, across and down.

## Area::size

Its share of the whole picture.

## Area::has

Whether a point lies on it.

## Area::meet

What two boxes have in common. Empty boxes have the size 0.

## Area::inside

How much of this box lies in the other one, 0 to 1.

## Area::with

The smallest box around both.

## Area::grown

With so much more on each side.

## Area::same

How alike two boxes are: what they share, against what they cover together.

## Sort

`Panel` is a surface of one colour, such as a card, a row or a button. `Picture` is something cut out of a surface, such as a chart or a photo. `Words` is a block of text.

## Thing

A box, its sort, and the words on it in reading order.

## Screen

Everything found on one frame, and up to three plain parts where words can lie.

## Screen::of

Finds it all in a frame and the lines of words read from it.

## Screen::at

The smallest thing under a point.
