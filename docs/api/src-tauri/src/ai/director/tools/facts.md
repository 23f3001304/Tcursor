# src-tauri/src/ai/director/tools/facts.rs

`look_at_recording`: what happened, in words. It costs far less than pictures and tells the AI where to look.

## ROOM

Room for the list, in tokens. About four hundred moments.

## LOOK_AT_RECORDING

The tool.

## shape

Wide, upright or square.

## head

Length, screen, webcam and sound. Without captions it says that what is spoken is not known, so that nobody makes it up.

## MOST_CLICKS

For so many clicks it is told what they hit and changed. Each one is looked at four times, which takes about a third of a second.

## came

What a click hit and what came of it.

## line

One moment: a click with the thing it hit and what it changed, something that changes without a click, typing, a dead or a still stretch, or what is said. Typed text is never told, only that there was typing.

## quiet_camera

The camera that `ai::screen::advice` proposes, in one line at the end.

## nothing

What is told instead for a film without a recording: that all of it is scenes, which there are, and what to call next.

## look

The list, for the whole recording or a part of it. A long one is told in rougher steps (`ai::context::thin`) until it fits.
