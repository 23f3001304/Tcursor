# scenes

A scene is film without the recording: only the ground of the video, and what you put on it. It is where a film asks its question, explains something the screen cannot show, puts one sentence on the whole picture, or says goodbye. A film may be all scenes, with the recording as a picture inside of them.

A new film may have no recording at all: then there is one scene to begin with, and nothing else to look at.

The op {"do": "scene", "secs": 4, "at": 0} puts four seconds in front of the recording, "at": 12.4 in front of that moment, and without `at` they are the end. The recording stops there and goes on after it. The answer names the scene and its seconds, such as 24 to 28: a graphic, a text or an effect for it goes exactly there, from its first second to its last. One graphic that fills the picture ({"behind": {"tone": "ground", "much": 1}}) and lives as long as the scene is the usual way. Change `secs` with change, the place with move_clip. {"do": "dissolve", "id": the scene, "secs": 0.4} lets the picture before it melt into it, on the clip after it lets it melt into the recording. A change-over from list_looks (place cut) works at its ends as at any cut. Two scenes that touch cut hard: a graphic that goes on over both does not notice.

Zooms, layouts and marks are about the recording and do nothing in a scene. There the camera belongs to the graphic.

## A camera over the sheet

`view` in `art` is a list of stops. The sheet can then be far larger than the picture, such as [6000, 3400], with things standing all over it, and the camera flies from one to the next.

- `to` a part's id, or `on` [x, y, w, h] of the sheet; neither is the whole sheet. `room` is the space around it, 0.06 to 0.2.
- `at` when it sets off, `secs` how long it flies: 0.5 to 0.7 is a snap, 0.9 to 1.3 a journey. Without `secs` it is 0.9; 0 cuts. The first stop is where it is from the start.
- `drift` how much closer it still gets each second, 0.02 to 0.04. Always give it: a camera that stands still is a slide.
- `turn`, `tip`, `flip` lean the sheet in front of it: tip 30 to 45 and turn -20 to 20 make it a table one looks across, and coming back to 0 makes the next thing a picture again. `way` "arc" rises on its way over what lies between, "straight" does not. `ease` "snap" for a hard, quick one.
- `blur` 0 to 1 is the shutter, 0.5 by itself while a camera flies.

Move to a thing 0.2 to 0.4 s before it is spoken of or comes, and stay until it has been read. Three to six stops for ten seconds. Things a camera leaves behind stay where they are, so build one place in which it all hangs together: the question on the left, the answer on the right, a line that runs from one to the other.

## The recording inside a graphic

A picture part shows live film instead of a file: "asset": "@screen" is the recording at this moment, "@cam" the webcam, "@12.5" the recording as it is from second 12.5 on. Only "@12.5" shows something in a scene, for a scene has no recording of its own.

- `see` {"x", "y", "w", "h"} from 0 to 1 shows only that part of it, and `zoom` goes closer. Measure the part with see and "of": "recording".
- `round`, `shade`, `tip`, `turn` as for every picture. In a `clip` group it takes the shape of the group.
- `tint` {"tones": ["#10204a", "#ffd9a0"], "much": 1} gives it two colours, dark and light. `soft` blurs it, in units. `tube` 0 to 1 bends it like an old screen.
- `marks` are drawn on it: {"kind": "marker", "on": [[x, y, w, h]], "at": 0.6, "secs": 0.8} strokes over lines of text one after the other, "under" draws a line below them, "frame" a box with a name from `names`, "focus" darkens all the rest.

A recording on a large ground with room for words beside it, tipped a little, with one thing marked on it, says more than a zoom. Use both.

{"say": "The question and its answer", "size": [3600, 900], "behind": {"tone": "#f3efe6", "much": 1}, "view": [{"to": "ask", "room": 0.12, "drift": 0.03}, {"at": 1.9, "secs": 1.0, "to": "shot", "room": 0.08, "drift": 0.03}], "parts": [{"id": "ask", "kind": "words", "text": "Where did\nthe time go?", "x": 700, "y": 450, "size": 210, "weight": 800, "fill": "#14110f"}, {"id": "shot", "kind": "picture", "asset": "@12.5", "x": 1900, "y": 110, "w": 1200, "round": 24, "shade": 1, "marks": [{"kind": "marker", "on": [[0.1, 0.2, 0.3, 0.05]], "at": 2.8, "secs": 0.7}]}]}
