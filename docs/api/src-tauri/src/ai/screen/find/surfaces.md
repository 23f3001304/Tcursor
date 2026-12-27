# src-tauri/src/ai/screen/find/surfaces.rs

Finds the rectangles of a page by their colour.

## WIDE

The width of the smaller picture that is searched. A line of one pixel still shows there.

## ALIKE

Neighbours whose colours differ by no more than this are one surface. A soft gradient is one surface too.

## LEAST

The smallest surface, in pixels of the smaller picture.

## SIDE

How much of each of its four sides a part must have to be a rectangle. Round corners take the rest.

## FILL

How full a hole must be to be a picture.

## SAME

Two boxes this much alike are one.

## SHADOW

A small hole this much like a surface is that surface with its shadow around it.

## SMALL

Up to this size a hole can be a shadow.

## WHOLE

What fills more than this in both directions is the page itself.

## Small

The smaller picture.

## small

Makes it, by the mean of each block of pixels.

## Part

One connected part: its box, its number of pixels, and how much of each side it touches.

## Part::size

Width and height in pixels.

## Part::large

Whether it is at least as large as a button.

## Part::has_sides

Whether it is a rectangle, as far as its sides tell.

## Part::area

Its box in shares of the picture.

## root

The number that stands for a connected part.

## label

Numbers all connected parts. `joined` says whether two neighbours belong together.

## parts

Boxes and sides of all parts that are large enough. It goes over the picture once by rows and once by columns.

## push

Adds a box unless it is the page itself or already known.

## surfaces

The surfaces of one colour, and what is cut out of the larger ones.
