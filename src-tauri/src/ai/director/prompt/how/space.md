# space

Things with depth: solid words and numbers, slabs with values, a logo, a machine, a 3D file of the user. A `stage` is a part of a graphic with a room in it. What lies in its `parts` becomes solid and stands in one light, throws one shadow and is seen by one eye. Titles stay flat, over the stage.

Ready-made: solid-word, solid-number, solid-icon, solid-bars, podium, stairs, coins, layers-apart, orbit. Take one through `like` and change its data, words, icon and `style`. Bodies that are cut open or come apart, labels that hold on to them, streams of things and an eye that goes from place to place: read "world".

The stage has a box as every part. In it x and y count from its corner, y down, in the units of the sheet; `z` comes towards the viewer. `deep` is how deep a part is. Kinds in a stage:

- box, oval (a ball), path and icon, pulled into depth; with `line` and no `fill` they are tubes. line: a tube that can be drawn with `draw`. words: solid letters. group. picture: a card with the picture on it, an SVG or a drawing of the user as a solid logo, a 3D model.
- solid with `shape`: cube, ball, capsule, cone, tube (`thick` its wall, without it a disc), ring (`thick` its body), turned: a coin, a cone, a lens from `points` [[how far out, how high], ...] in units, from the middle below, around the outside, to the middle on top.
- Not in a stage: chart, link. Build them from boxes with `many` and `data`.

The studio. Give the floor a colour and the stage becomes a photo studio: `floor` {"y": 800, "fill": "ground", "mirror": 0.3}. The floor goes over into the wall without a line, a large lamp stands close by, things darken the floor where they touch it. `mirror` 0 to 1 shows them in it: 0.1 to 0.3 on light floors, 0.5 to 0.7 on dark ones. Let the stage fill the sheet and give the drawing `behind` with the same colour and "much": 1, then the floor fills the picture in any shape. A colour of its own that still follows the style is a mixture: "accent>ground/0.85" is deep, "second>ground/0.55" soft, "accent" loud. Without `fill` a floor only carries the shadows.

`stuff` is what a part is made of. paper and rubber: matt, for slabs, sheets and figures. satin: plates and cases. lacquer: letters with a gloss. stone: with grains. brushed and metal: discs, caps, rings. glass, glow (a thin ring or a small light, never a large face), and the plain matte, clay, glossy. One or two materials in a picture. `round` its edges: 2 to 6 look cut, 20 and more look like toys.

`fill` one colour. `tip`, `flip` and `turn` lean a part, swing it like a door and roll it, in degrees; `about` is the point it turns around, in the units around it. "tip": 90 lays words on the floor, to be read from above.

- `eye` {"turn": -20, "tip": 8, "zoom": 1.1, "near": 0.4, "focus": 0.3, "sharp": "bar:5"}: turn walks around, tip looks down from above, near 0 is a long lens and 1 a wide one, x, y, z the point it looks at. `focus` 0 to 1 makes soft what is nearer or further than `sharp`. A camera that hardly stops says depth: "turn": [[0, -44], [2.6, -30, "out"], [-0.01, -24, "even"]].
- `lamp` {"turn": -60, "up": 36, "soft": 0.4}: low and from the side, so that every body has a light and a dark side. "up": 20 draws long shadows over things that lie. "turn": -128 shines from behind and darkens the front edges of sheets.

A model (glb, gltf, obj) is a picture part with its `asset`. list_assets with its id says its parts and movements. `act` is one of its movements and `play` its second. `joints` moves parts of it by name: {"Head": {"turn": "8 * sin(t * 2)"}}; also flip, tip, x, y, z, scale. `fill` gives all of it one colour.

What looks right:

- A poster at every moment: the things fill 70 to 95 percent of the picture, the title stands small in a corner.
- A low eye (`tip` 6 to 15) makes things large; 20 to 30 is for what lies in layers; 60 for figures on the floor.
- One lit thing: the one that matters wears `accent`, all others `card`, `line` or the colour of the floor. A word in the colour of its room looks strong.
- One fine detail that is found at the second look: a scale along an edge, grooves in a plate, a thin ring.
- Real things and clear forms: slabs, sheets, discs, figures, machines. No people, no animals, no toys, no blocks with icons on them.
- Text in the room is engraved: on the front of a body, `deep` 1 to 2, z just out of the face. Names beside things are flat words with `pin`.
- Words the camera flies past stand left and right by turns, and the next one comes when nothing in front covers it.
- Things rise, stand up, unfold or drop into place. fade makes a body look like glass: animate `h`, `tip` or `y` with "out(grow)" and "come": {"how": "none", "each": 0.12}, or use pop with "ease": "out".
- It takes the computer longer than flat drawings: one or two in a film.

{"say": "A name in its own colour", "size": [1600, 900], "behind": {"tone": "accent", "much": 1}, "parts": [{"id": "stage", "kind": "stage", "w": 1600, "h": 900, "floor": {"fill": "accent", "mirror": 0.35}, "lamp": {"turn": -52, "up": 40, "soft": 0.45}, "eye": {"turn": [[0, 30], [-0.01, 18, "even"]], "tip": 7, "near": 0.45, "zoom": 1.08, "x": 780, "y": 490}, "parts": [{"id": "name", "kind": "words", "text": "Harbor", "x": 800, "y": 470, "size": 440, "weight": 820, "deep": 150, "fill": "accent", "stuff": "lacquer", "flip": [[0, -70], [1.5, 0, "out"]]}]}]}
{"say": "Two slabs", "style": "clay", "size": [1600, 900], "behind": {"tone": "ground", "much": 1}, "data": {"rows": [{"name": "Before", "value": 12, "tone": "card"}, {"name": "Now", "value": 31, "tone": "accent"}]}, "parts": [{"id": "stage", "kind": "stage", "w": 1600, "h": 900, "floor": {"y": 800, "fill": "ground", "mirror": 0.12}, "lamp": {"turn": -62, "up": 34, "soft": 0.35}, "eye": {"turn": -26, "tip": 7, "near": 0.4, "y": 480, "zoom": 1.25}, "parts": [{"id": "slab", "kind": "group", "x": "480 + 340 * i", "w": 300, "h": 800, "many": {"data": "rows", "lay": "still"}, "come": {"how": "none", "at": 0.3, "each": 0.3}, "parts": [{"id": "body", "kind": "box", "y": "800 - v / most * 680 * out(grow)", "w": 300, "h": "v / most * 680 * out(grow)", "deep": 300, "round": 3, "fill": "row", "stuff": "paper"}, {"id": "value", "kind": "words", "text": "{v * out(grow):0}", "x": 28, "y": "880 - v / most * 680 * out(grow)", "z": 151, "size": 120, "deep": 1.2, "side": "left", "weight": 480, "fill": "ink"}]}]}]}
