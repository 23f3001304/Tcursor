# space

Things with depth: solid words and numbers, bars on a floor, a logo, a character, a 3D file of the user. A `stage` is a part of a graphic with a room in it. What lies in its `parts` becomes solid and stands in one light, throws one shadow and is seen by one eye. Titles stay flat, over the stage.

Ready-made: solid-word, solid-number, solid-icon, solid-bars, podium, stairs, coins, layers-apart, orbit, trophy, sunny (a character), solid-confetti. Take one through `like` and change its data, words, icon and tones. Bodies that are cut open or come apart, labels that hold on to them, streams of things and an eye that goes from place to place: read "world".

The stage has a box as every part. In it x and y count from its corner, y down, in the units of the sheet; `z` comes towards the viewer. `deep` is how deep a part is. Kinds in a stage:

- box, oval (a ball), path and icon, pulled into depth; with `line` and no `fill` they are tubes. line: a tube that can be drawn with `draw`. words: solid letters. group. picture: a card with the picture on it, an SVG or a drawing of the user as a solid logo, a 3D model.
- solid with `shape`: cube, ball, capsule, cone, tube (`thick` its wall), ring (`thick` its body), turned: a bowl, a bottle or a cup from `points` [[how far out, how high], ...] from the bottom up.
- Not in a stage: chart, link. Build them from boxes with `many` and `data`.

`stuff` is what a part is made of: matte, clay (soft, for characters), glossy, metal (coins, cups), glass, glow. `round` its edges. `fill` one colour. `tip`, `flip` and `turn` lean it, swing it like a door and roll it, in degrees; `about` is the point it turns around.

- `eye` {"turn": -20, "tip": 14, "zoom": 1.1, "near": 0.4}: turn walks around, tip looks down from above, near 0 is a long lens and 1 a wide one, x, y, z the point it looks at. A camera that never stops says depth: "turn": [[0, -40], [1.6, -18, "out"], [-0.01, -8, "even"]]. Tip 8 to 24, turn within 40.
- `floor` {"y": 600} carries the shadows; {} puts it under the lowest thing. Leave it out when things float.
- `lamp` {"turn": -34, "up": 54, "warm": 0.2, "soft": 0.5}, seldom needed.

A model (glb, gltf, obj) is a picture part with its `asset`. list_assets with its id says its parts and movements. `act` is one of its movements and `play` its second. `joints` moves parts of it by name: {"Head": {"turn": "8 * sin(t * 2)"}, "Arm.R": {"tip": -40}}; also flip, x, y, z, scale. A model without movements lives through joints and a little bob of its `y`. `fill` gives all of it one colour.

A character from solids: a ball for the body, balls pressed flat for the eyes (`deep` small, `z` just out of the body), capsules for arms and legs with `about` at the joint, clay for all of it. The ready-made sunny is a whole one to learn from.

What looks right:

- One hero. Three to six things, large, with room around them. Rounded edges, two or three colours, one accent.
- Things that stand have their lower edge on the floor. Text in the room: size 46 or more, `deep` a fifth of its size, never a sentence. Words the camera flies past stand left and right by turns, and the next one comes only when nothing in front of it covers it: two words over each other can be read by nobody. A sentence that explains stays flat, over the stage.
- Let things come with pop, up, down or grow, or let them grow with `grow`; fade makes them look like glass.
- Bars in a room are for few numbers, each with its value on it. For reading exact numbers take a flat chart.
- On a dark ground a wide, very soft oval of "card" under the stage gives the floor light.
- It takes the computer longer than flat drawings: one or two in a film.

{"say": "A name that turns", "size": [1600, 900], "behind": {"tone": "ground", "much": 1}, "parts": [{"id": "stage", "kind": "stage", "w": 1600, "h": 900, "eye": {"turn": [[0, 30], [-0.01, 12, "even"]], "tip": 8}, "parts": [{"id": "name", "kind": "words", "text": "Harbor", "x": 800, "y": 450, "size": 340, "weight": 820, "deep": 90, "fill": "accent", "stuff": "glossy", "flip": [[0, -80], [1.2, 0, "out"]], "come": {"how": "grow", "secs": 0.7}}]}]}
{"say": "Two boxes and a ball", "size": [1600, 900], "parts": [{"id": "stage", "kind": "stage", "w": 1600, "h": 900, "floor": {"y": 700}, "eye": {"turn": -24, "tip": 16}, "come": {"how": "pop", "each": 0.2}, "parts": [{"id": "low", "kind": "box", "x": 420, "y": 480, "w": 220, "h": 220, "round": 26, "fill": "second"}, {"id": "high", "kind": "box", "x": 700, "y": 340, "w": 220, "h": 360, "round": 26, "fill": "accent"}, {"id": "ball", "kind": "solid", "shape": "ball", "x": 980, "y": "520 - 160 * abs(sin(t * 3))", "w": 180, "h": 180, "stuff": "glossy", "fill": "third"}]}]}
