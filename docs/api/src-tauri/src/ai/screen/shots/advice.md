# src-tauri/src/ai/screen/shots/advice.rs

A quiet camera for a recording, from what each click hit and changed. `look_at_recording` tells it to the director as a proposal.

## Happening

One click, the thing it hit, what looks different afterwards without that thing, and when the change is over.

## Stay

A place for the camera with its time.

## EARLY_MS

How long before the click the way there begins.

## READ_MS

How long a result stands before the camera leaves it.

## JOIN_MS

With less than this between two stays the camera travels on instead of going out.

## SHORTEST_MS

Stays shorter than this are left out.

## PAGE

When what changed covers more than this, it is a new page.

## CALM

Two stays become one when the picture that holds both is at least this close, compared with the wider of the two.

## Happening::all

The box around the click and its result.

## Happening::new_page

Whether most of the page changed. Such a moment is shown whole.

## camera

One stay for a click and its result where both fit in one picture. Where they do not, first the click and then the result. Nothing where the whole page changes. Neighbours go through `calm`.

## calm

Stays that touch and fit in one picture nearly as close become one, so that the camera rests over a form instead of hopping from field to field.
