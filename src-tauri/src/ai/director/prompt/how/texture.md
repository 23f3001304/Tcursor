# texture

`ink.stuff` is what the letters are made of. {"look": "grain"} takes a ready-made one with its colours. Your own is made of formulas, worked out for every point of every letter:

- `tone`: where in `ink.tones` the point lies, 0 to 1. Or `red`, `green`, `blue` for the colour itself.
- `cover`: 0 leaves a hole, 1 is solid: print dots, worn ink, stencils, letters that burn away.
- `light` -1 to 1 darker or brighter. `high`, `bevel`, `gloss`, `metal` make relief and shine: leave them out unless the user asks for a real material.
- `scale` makes the pattern larger, `speed` faster, `over` lays it over all, line, word or letter.

A point knows `x`, `y` in letter heights from the middle, `u`, `v` 0 to 1 across, `e` how far inside the edge it lies in letter heights (0 at the edge, about 0.08 in the middle of a stroke), `t` seconds, `i` the letter, `r` its chance, `p` how much of it has come in.

`warp` pushes the finished text about: `x` and `y` in letter heights. `air` draws on the whole picture behind the letters, or in front with `front` true: `much` 0 to 1 how much, `tone` where in `air.tones`. Both know `x`, `y` in letter heights from the middle of the text, `u`, `v` across the picture, `t`, `left`, `len`, and `p` how much of the text is there. `air` also knows `on`, 1 on a letter, and `near`, falling from 1 to 0 around them.

Whole examples of `words`:

{"ink": {"tones": ["#e8432e", "#f7c59f"], "stuff": {"tone": "v * 1.1 + (rand(floor(x * 150), floor(y * 150)) - 0.5) * 0.7", "over": "line"}}}
{"ink": {"tones": ["#17130f"], "stuff": {"cover": "smoothstep(0, 0.06, p * 1.1 - fbm(x * 4, y * 4))"}}}
{"ink": {"tones": ["#f3eee4"], "stuff": {"cover": "step(0.32, fract(e * 26 - t * 0.6))"}}}
{"warp": {"x": "(rand(floor(y * 7), 1) - 0.5) * 9 * (1 - p)"}}
{"air": {"tones": ["#e8432e"], "tone": "0", "much": "fill(length(x, y) - 14 * snap(t / 0.7))"}}
{"air": {"tones": ["#f3eee4"], "tone": "0", "much": "step(abs(fract(y * 0.5 + t * 0.2) - 0.5), 0.004) * step(on, 0.5) * p"}}
