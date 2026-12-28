# rendered

Real things in real light: a key in a drawer, a phone on a table, a map of paper with lamps. A film of drawn shapes looks cheap beside one such shot. Take run_in with "blender" for the two to six moments a story is about, and draw only what is said on top. TCursor has a kit for it: you say what stands where, the kit knows materials, light and lens.

A whole script. The first line says what it makes:

```
# A tablet on a wooden table rises towards the camera in the morning sun.
from tc import *
shot(secs=3)
window(size=1.6)
ground(wood("#2a1810", "#5b3520"))
body = plate(rounded(24, 16.4, 1.3), 0.6, metal("#8d9096", worn=0.05, rough=0.3), bevel=0.18)
glass = plate(rounded(23.4, 15.8, 1.1), 0.05, plastic("#08090b", 0.12), (0, 0, 0.6))
app = picture(IN + "/app-3f2a.png", 21.8, 14.2, 0.5, (0, 0, 0.66), rough=0.12, shine=0.55)
pad = group(body, glass, app, at=(0, -8.2, 0))
move(pad, [(0.3, (0, 0, 0)), (1.3, (58, 0, 0), "spring")], "turn")
camera([(0, (-15, -58, 33), (0, -1, 2)), (3, (-6, -55, 23), (0.5, -4, 6.4))], lens=60, blur=0.3)
print(film())
```

One unit is 1 cm. x goes right, y away from the camera, z up. "with": ["app-3f2a"] puts that picture of the shelf into IN.

- shot(secs, size): "wide", "tall", "square"; at most 12 s, best 3 to 5. colours="true" keeps the exact colour of a brand. clear=True has no ground.
- Materials: metal(colour, worn, rough), enamel(colour, chips), paint(colour, chips), wood(dark, light, gloss), leather(colour, worn), paper(colour, stains), cloth(colour), plastic(colour, rough), clear(colour), stone(ground, chips), wall(colour), glow(colour), plain(colour). scale= for things much larger (0.2) or smaller (3) than a hand.
- Shapes, lying on z=0 until you put them up: plate(outline, thick, m, at, holes=[...]) from rounded(w, h, r), disc(r), arc(c, r, a, b) or flowing([a few points]) for a soft outline of your own; box(size, m, at), turned([(radius, height), ...], m) for cups, bottles, bulbs, screws, soft between the points; ball, ring, tube(points, r, m), coil, sheet(w, h, m), ground(m), words(text, size, m, at, face="sign"), picture(file, w, h, r, at). cut(o, tool) takes a shape away, stand(o) turns it to the camera, group(a, b, at=hinge), copies(o, places) for hundreds.
- Soft things: cushion(outline, thick, m, at, holes=[...]) is a body like a sock, a pillow, a bag, a leaf; ten points are enough, the outline flows; over=f(x, y), a height, lays it over a thing. m is knit(colour, stitch=0.45), cloth(colour) or leather(colour). wound(r) is a ball of wool, tube(points, 0.12, yarn(colour)) a thread.
- Light: window(to, way, size) is low sun with bars and leaves in it. At night: window(power=0.5, colour="#86b6da", leaves=False) and lamp(at) or pool(at, to). soft(at, to, size, power) is a large soft light, also as a rim from behind. air(colour, power) under 0.2. dust(around) in a beam.
- move(thing, [(second, value, ease), ...], what): "at", "turn" in degrees, "size", "glow", and "power" of a light. Ease: even, in, out, back, line, hold, spring. each(f) calls f(t) for every picture, for what hangs on something else.
- camera([(second, from, to, sharp), ...], lens, blur): it glides through all points. sharp is what is in focus; let it go from one thing to the next.
- film() draws all pictures, still(second) one. It finds by itself how large and how clean the time allows.

First a still, then the film: print(still(1.5)) takes seconds, and you see it. Check that the thing fills the picture, that words are readable, that nothing is cut off. Then change the last line. Two or three stills are normal. A film takes some minutes.

What makes it look real:

- One thing is the hero and fills 60 to 90 percent of the picture. Near, with a long lens (60 to 90) and blur 0.4 to 0.8. Wide views: blur under 0.15.
- Light from one side, low, with a shape in it. Half of the picture may be dark. Never light everything.
- Two or three materials that belong together, one strong colour, on one thing. Used, not new: worn 0.3 to 0.7, chips 0.3, a crumb, a scratch, a corner turned up.
- Every shape has thickness and a soft edge. Nothing floats: it lies, stands, hangs or leans. Three small things nobody asked for (a pencil, a button, a ring of coffee) make a place out of it, half out of the picture.
- True sizes. A phone is 7.2 x 15 x 0.8, a mug 8 x 9, a key 6, a card 8.5 x 5.4, a door 90 x 200.
- Real words on things: a name, a date, a number. Few and large.

What makes it move well:

- Things move because something pushes, pulls, falls or is switched on. Heavy things start slowly and stop hard with a little swing ("spring"); light ones flutter.
- One movement at a time. The camera moves slowly the whole time and is never quite still.
- Something happens in the first half second, and the last half second is calm.

From shot to shot something stays: the same object, number, colour or shape in the same place of the picture. End one shot on a round lamp and begin the next on a round button of the same size. Write the numbers of both cameras down before you render. Keep places and materials of a story in one block that you copy into each script.

Never: people, faces, hands or animals out of shapes, floating icons, glass cards in space, neon, confetti, a turning logo, a phone that flies. If a person belongs in it, show what they leave behind.

In the film it is a picture part: "asset" is its id, x 0, y 0 and the size of the graphic, "fit": "cover". Words lie over the calm side of the shot, large and few, after the movement and not during it. Give every shot its sound (how_to sound): the click of the lock, the lamp, paper.
