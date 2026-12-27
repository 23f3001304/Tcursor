# src/shared/brand/sunrise/shader.ts

The logo is one fragment shader on one triangle. Its uniforms are the fields of `Pose` and `Look`.

## VERT

A triangle that covers the canvas.

## FRAG

Coordinates: the tile reaches from -1 to 1 on both axes, y points up.

- `tile` is the outline as a distance: the recorder pill (`morph` 0), the icon tile (`morph` 1), or a rounded rectangle of size `room` (`grown` 1), with the neck of the leaping dot (`skin`) melted in.
- `hour` colours everything for the time of day: night, a coral dawn halfway, day. A plain mix of night and day turns grey in the middle.
- `crest` is the outline of a wave. It sways around the picture of the icon instead of drifting away from it. `swell` lets the two waves in front of the sun lie level around `cradle`.
- `start` is the nearest wave that hides a pixel. What lies behind it is not worked out, which changes nothing in the picture.
- Six waves are drawn from far to near, with the sun between the second and the third. `layers` draws only some of them on a transparent ground, so page content can stand between two canvases.
- `bars` are the level bars of the recorder, which become the sea (`flow`).
- `glint` puts the light of the sun on the water.
- The result is premultiplied, with a soft shadow outside the tile (`shade`).
