# craft

How a picture gets good. Read it before the first graphic.

What to build out of what:

- Letters, lines, marks, abstract forms, pieces of an interface, data, light: out of parts. They are sharp and wear the colours of the film.
- People, animals, plants, food, places, things of daily life: a picture or a model, the user's own or made ("assets"). Without one leave the thing out and show what it leaves behind: a shadow, a door of light, its name, its number, the message it sends.
- Data: a drawn chart, never pictures of coins or little men in a row.

One set of assets for the whole film, five to ten pieces, and nothing beside it. Take the form out of THIS subject: its mark, a letter, the wave of a tide, the hole of a record. Vary only that: longer, half, open, doubled. A film the user names is there to learn from, what it does and why; never take its forms, colours or order of pictures. All of them have the same run of two colours, the same softness, the same light. Then the same pieces come back as everything: a train, a ring around the name, the ground of a tile, the icon in an app, the point of an i, the last picture.

Light. Decide where it comes from and keep it for the whole film.

- Bright suits most products: a ground of nearly white, two wide soft lights of ONE colour at the lower corners that breathe, two thirds of the picture empty, and the set on it in full colour. Dark for a night, for the deep, for one beat.
- The ground is a run between two near tones, not one flat colour. A large oval with `soft` 200 to 300 in the corner of the light.
- What faces the light is lighter: `fill` with two near tones and one `turn` for all, a line of 2 units in white/0.9 on the edge.
- Two shadows: `shade`, and a thin dark oval with `soft` 40 where a thing touches.
- Only the hero may shine.

Depth. Three planes in every main frame, and they move at different speeds:

- far: huge and faint, a word at ink/0.05, a grid, a horizon. It moves 20 to 60 units a beat.
- the middle: the hero, sharp, half of the picture or more, its edge cut off when it can bear that.
- near: one form of the set at a corner, cut off by the edge, `soft` 40 to 80. It moves 100 to 200 units, the other way or faster.
- The `view` closes in, 3 to 8 % in a beat. A photo gets planes of its own with split_picture. For a real room take a stage: "space", "world".

One fine detail in each picture: a time, figures on an axis, a cursor that blinks, a row that goes on behind the edge. 

Round movement. It joins things that a cut would only put side by side:

- Orbit: the pieces of the set circle around the name in depth, small, dim and out of focus behind it, large and sharp in front, two or three cut off by the edge. They open out of the middle in a second, go on at 20 to 40 degrees a second, and in the end close to a line, a point or a button, and that is the next thing. Whole: ring-of-shapes, give it your own outlines.
- Train: many pieces run in one after the other along a drawn way (`along`, `way`) and close to a circle, a row or the outline of a letter.
- Wheel: cards on a wheel whose middle lies far below the picture (`about` 1500 units and more below them). It turns by one card and rests while that is read. Whole: card-wheel.
- Gathering: a wide soft cloud turns, becomes smaller and firmer, and is a ball, a globe or a button in the end.
- Rings of light: two or three thin rings leave a thing when it speaks, sends or is pressed. Each is wider and fainter than the last.

A circle says: this belongs together, it goes on. For an order or a contrast take a line. One of each in a film is enough.

{"say": "One message in the light", "size": [1600, 900], "fit": "cover", "behind": {"tone": "ground", "much": 1}, "tones": {"ground": "#f6f7fc", "accent": "#ff6a3d"}, "view": [{"on": [0, 0, 1600, 900], "room": 0, "drift": 0.02}], "parts": [{"id": "air", "kind": "box", "x": -200, "y": -200, "w": 2000, "h": 1300, "fill": {"tones": ["#ffffff", "#e2e8fb"], "turn": 60}}, {"id": "lamp", "kind": "oval", "x": -420, "y": 420, "w": 1100, "h": 900, "fill": "accent/0.35", "soft": 260, "alpha": "0.8 + 0.2 * sin(1.4 * t)"}, {"id": "far", "kind": "words", "text": "Tuesday", "x": [[0, 860], [4, 800, "even"]], "y": 330, "size": 420, "weight": 800, "fill": "#101728/0.05"}, {"id": "note", "kind": "group", "x": 380, "y": 360, "w": 840, "h": 210, "come": {"how": "up", "secs": 0.6, "far": 60}, "parts": [{"id": "touch", "kind": "oval", "x": 30, "y": 176, "w": 780, "h": 60, "fill": "#24305c/0.35", "soft": 40}, {"id": "card", "kind": "box", "w": 840, "h": 210, "round": 44, "fill": {"tones": ["#ffffff", "#eef1fb"], "turn": 60}, "line": "#ffffff", "thick": 2, "shade": 0.35}, {"id": "mark", "kind": "oval", "x": 44, "y": 55, "w": 100, "h": 100, "fill": "accent"}, {"id": "what", "kind": "words", "text": "High water in ten minutes", "x": 180, "y": 84, "side": "left", "size": 50, "weight": 600, "fill": "#101728"}, {"id": "when", "kind": "words", "text": "Tide, 06:08", "x": 180, "y": 142, "side": "left", "size": 32, "fill": "#101728/0.6"}]}, {"id": "near", "kind": "oval", "x": [[0, 1240], [4, 1380, "even"]], "y": 560, "w": 640, "h": 640, "fill": {"tones": ["#ffd9c4", "#ff6a3d"], "turn": 60}, "soft": 46}]}
{"say": "Halves of a disc around a name", "size": [1600, 900], "fit": "cover", "behind": {"tone": "ground", "much": 1}, "parts": [{"id": "back", "kind": "path", "d": "M0 150A100 100 0 0 1 200 150Z", "x": "700 + 640 * cos(i * 1.047 + 0.6 * t) * smoothstep(0, 1.1, t)", "y": "350 + 270 * sin(i * 1.047 + 0.6 * t) * smoothstep(0, 1.1, t)", "w": 200, "h": 100, "many": {"n": 6, "lay": "still"}, "scale": "(0.9 + 0.5 * sin(i * 1.047 + 0.6 * t)) * smoothstep(0, 1.1, t)", "turn": "i * 70", "alpha": "1 - step(0, sin(i * 1.047 + 0.6 * t))", "soft": "-16 * min(0, sin(i * 1.047 + 0.6 * t))", "fill": {"tones": ["#7a1f10", "accent", "#ffe2cf"], "turn": 70}}, {"id": "name", "kind": "words", "text": "Harbor", "x": 800, "y": 450, "size": 190, "weight": 760, "come": {"how": "soft", "at": 0.5}}, {"id": "front", "kind": "path", "d": "M0 150A100 100 0 0 1 200 150Z", "x": "700 + 640 * cos(i * 1.047 + 0.6 * t) * smoothstep(0, 1.1, t)", "y": "350 + 270 * sin(i * 1.047 + 0.6 * t) * smoothstep(0, 1.1, t)", "w": 200, "h": 100, "many": {"n": 6, "lay": "still"}, "scale": "(0.9 + 0.5 * sin(i * 1.047 + 0.6 * t)) * smoothstep(0, 1.1, t)", "turn": "i * 70", "alpha": "step(0, sin(i * 1.047 + 0.6 * t))", "soft": 0, "fill": {"tones": ["#7a1f10", "accent", "#ffe2cf"], "turn": 70}}]}
