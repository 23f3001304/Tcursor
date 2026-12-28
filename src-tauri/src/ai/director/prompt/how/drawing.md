# drawing

A part has an `id`, a `kind` and a box: `x`, `y` its top left corner, `w`, `h` its size, in units of the sheet. Parts in a group count from the group's corner and move with it. Later parts lie over earlier ones.

Kinds and their own keys:

- box: `round` corners. oval: `part` 0 to 1 is how much of it there is, clockwise from the top, for rings.
- line: `points` [[x, y], ...], each number of them can move; `round` bends its corners. Or `curve`: two formulas, across and down, in which `u` goes from 0 at its start to 1 at its end, as in ["u * 1600", "450 + 90 * sin(u * 40 - t * 6)"]: one clean line for sound, water, springs and orbits. With `fill` all between it and the straight way from its start to its end is full; a third formula is its other edge, for bands. path: `d` as in SVG; `into` another outline and `morph` 0 to 1 how far it has turned into it. link: `from` and `to` are ids of parts, `bend` straight, curve or corner. All three: `tips` ["none", "arrow"], also dot; `dash` [long, gap].
- words: `text`, `size`, `weight` 100 to 1000, `font` rounded, classic, typewriter, poster, italic, hand, `side` left, middle, right. With `w` they are wrapped and stand in the middle of the box's height; without it x, y is their middle, or their left end with `side` left. {0>128} counts up. {name}, {note} and {v} are those of the row, {v * grow:0} is a formula with 0 digits. Typing, words that come one by one and one word that is different: see "letters".
- icon: `icon` a name from find_icons, `thick` its line. "-filled" names are solid.
- picture: `asset` an id from list_assets: a picture, a moving one or a drawing the user added. With only `w` or only `h` it keeps its proportions. It is shown whole within its box; `clip` true fills the box and cuts off the rest. `round` its corners, `shade` a shadow that follows its outline. A moving one runs from when it comes, again and again; `play` is the second to show instead, as in 0.4 to hold it or "t * 0.5" for half the pace.
- paper: a ground of dots without an end, for a camera that flies over the sheet. `paper` grid, lines or crosses; `size` the gap, `thick`, `line` their colour, such as "quiet/0.3".
- chart: see "charts". group: `parts`; `clip` true cuts at its box. stage and solid: things with depth, see "space".

For all: `fill` a colour, or {"tones": ["#fff", "accent"], "turn": 90} for a run from the top down; `line` the colour of the outline and `thick`; `alpha`; `turn` degrees like a wheel, `tip` and `flip` lean it into the room, `scale`; `about` [x, y] the point it turns around; `shade` 0 to 1 a soft shadow, `glow`, `soft` blurs the edges of any filled shape, such as 100 for a cloud of colour; `draw` 0 to 1 how much of its line is there; `along` the id of a line it rides on and `way` 0 to 1 how far.

`many`: the part again and again. {"data": "steps", "lay": "across", "gap": 40} once for each row; or {"n": 26}, or for each unit of each row, see "infographics". `gap` is 24 when you do not say it. `lay` across, down, grid with `across`, ring with `far`, still (all in one place, for formulas). The colour "row" is the row's tone and the icon "row" its icon.

`come` and `go`: `how` fade, up, down, left, right, grow, pop, draw, wipe, rise, spin, flip, soft, type, none (a hard cut: all there or gone from one frame to the next, with the ground); `at` seconds after the start, or for `go` before the end; `secs`; `ease`; `far`; `each` seconds between copies the parts of a group or the words of a text.

A number may be 40, or keys [[0, 0], [0.6, 40, "out"], [-0.5, 40], [0, 90, "in"]] with [second, value, ease], where a time below zero counts from the end, or a formula: "20 * sin(t * 3)". Names: `t` seconds, `left` until the end, `len`, `p` how far it has come, `grow` how far its numbers have counted, `i` and `n` which copy and of how many, `j` the copy around it, `r` a chance number of the copy, `v`, `v2`, `v3` the row's values, `most` and `sum` over the table. The functions are in "formulas".

A character is a group of simple outlines, and it lives through small movements that never stop:

- Build it from few large shapes: one body, two eyes, a mouth, arms and legs as thick lines with a round end. Three colours and one dark. Big eyes, set low and apart, look friendly.
- Standing: the body bobs, "y": "-14 * abs(sin(t * 3))". Breathing: "scale": "1 + 0.012 * sin(t * 2)" with `about` at its feet. The face moves a little less and later than the body.
- Blinking: hide the eyes for a moment, "alpha": "step(0.05, abs(fract(t * 0.37) - 0.5))", and show a short line instead.
- An arm turns around the shoulder: `about` its joint, "turn": "14 * sin(t * 9)". An arm with a hand is a group in a group.
- Talking: the mouth's "scale" follows "0.4 + 0.6 * abs(sin(t * 11) * sin(t * 4.7))".
- It comes in from an edge with `ease` "over", looks at what matters, and leaves the way it came.
- list_assets first: when the user has a character of their own, use that one and not yours. `like` "friend" is a whole one to learn from. An SVG of yours goes in as `svg`: give its groups ids such as arm and head, then move them by those ids.

{"say": "A ball that jumps", "size": [800, 800], "parts": [{"id": "shadow", "kind": "oval", "x": 300, "y": 700, "w": 200, "h": 30, "fill": "#000000/0.3", "soft": 16, "scale": "1 - 0.4 * abs(sin(t * 4))"}, {"id": "ball", "kind": "oval", "x": 320, "y": "540 - 260 * abs(sin(t * 4))", "w": 160, "h": 160, "fill": {"tones": ["#ffb08a", "accent"], "turn": 70}}]}
{"say": "Steps on a way", "size": [1600, 500], "data": {"s": [{"name": "Plan", "icon": "map"}, {"name": "Do", "icon": "hammer"}, {"name": "Show", "icon": "video"}]}, "parts": [{"id": "way", "kind": "path", "d": "M60 250C400 20 700 480 1000 250S1500 120 1540 250", "line": "line", "thick": 10, "come": {"how": "draw", "secs": 1.4}}, {"id": "step", "kind": "group", "y": 150, "w": 300, "h": 200, "many": {"data": "s", "gap": 320}, "come": {"how": "pop", "at": 0.4, "each": 0.4}, "parts": [{"id": "disc", "kind": "oval", "x": 75, "w": 150, "h": 150, "fill": "accent"}, {"id": "sign", "kind": "icon", "icon": "row", "x": 115, "y": 40, "w": 70, "fill": "#ffffff"}, {"id": "name", "kind": "words", "text": "{name}", "y": 160, "w": 300, "h": 60, "size": 48, "side": "middle"}]}]}
