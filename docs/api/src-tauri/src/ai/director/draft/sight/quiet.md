# src-tauri/src/ai/director/draft/sight/quiet.rs

Zooms for a whole recording without any AI, from the same look at the screen that the director uses. "Zoom where I click" in the editor asks for them.

## MOST_CLICKS

A recording with more clicks is left to the plain zooms on the clicks, because every click takes about a third of a second to look at.

## MOVE_MS

How long the camera takes to get there and to go out again. Less in a short stay.

## CURVE

The movement of the camera both ways.

## SHORTEST_MS

A stay that the user's own zooms leave less room than this gets no zoom.

## Workspace::quiet_zooms

Close on what a click hits and changes, wide where the page changes, around the zooms that are there already. `None` when nothing can be seen in the recording.
