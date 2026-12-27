# movement

Letters begin at the pose `from`. Then every step takes them to its pose `to`; a step without `to` brings them to rest.

- A pose: `x`, `y` (down is positive), `z` (towards the viewer), all in letter heights; `turn` like a wheel, `flip` over the top, `spin` around the side, in degrees; `size`, `wide`, `tall` (1 is normal); `weight` and `width` added to the letters' own, with the line making room; `slant`; `alpha`; `blur` in letter heights; `apart`; `dust` and `wrong` 0 to 1 (eaten away, wrong signs); `room` how much of its place it takes, 0 closes the line up around it, so that words can join a line or leave it; `tone` a colour; `chance` 0 to 1 makes the distances different for each; `slot` true hides what is outside of its own line, so that it slides out of nothing.
- A step: `at` seconds after the start, or `end` true and then `at` counts back from the end; `secs` for one part; `spread` seconds from the first part's start to the last one's; `by` letter, word, line, all; `order` first, last, middle, edges, chance; `ease` snap (fast, then settles), out, in, smooth, even, ticks, over, spring, bounce; `who` all, accent, rest, odd, even, word numbers from 0, or the words themselves, such as ["grow", "fall"], so that a word can do what it says; `around` middle, top, bottom, left, right: the hinge.
- `waves` go on as long as the text stands: {what, much, secs, lag, shape, by, who}. `what` is any number of a pose, `shape` sway, beat, hop, shake, drift, round. Keep them for weight and width; letters that float up and down look cheap.
- `play` writes the movement as formulas: a list of {by, who, around, slot} with a formula for any number of a pose. `size`, `wide`, `tall`, `alpha`, `room` multiply, the rest is added.

A formula in `play` knows: `t` seconds since the text began, `left` until it ends, `len` both; `i` of `n` its number, `k` the same from 0 to 1, `r` its chance from 0 to 1; `x`, `y` where it rests; `word`, `line`; `pw` how wide its part is, `j` of `jn` a letter's number in its word or a word's in its line; `aw`, `ah` how large the whole text is; `pic_w`, `pic_h` the picture, `win_x`, `win_y`, `win_w`, `win_h` the middle and the size of the window, `eye` how far away the viewer is; `mx`, `my` where the pointer is and `cx`, `cy` where the last click was, seen from the letter in letter heights; `click` seconds since that click.

One after the other: "snap((t - k * 0.3) / 0.6)" is a letter's own way from 0 to 1. Leaving: "into((0.3 - left) / 0.3)" goes from 0 to 1 at the end.

Whole examples of `words`:

{"motion": "line-up", "play": [{"by": "all", "size": "0.96 + 0.07 * t / len"}]}
{"from": {"y": 1.1, "slot": true}, "steps": [{"secs": 0.7, "spread": 0.14, "by": "line", "ease": "snap"}, {"at": 1.6, "secs": 0.5, "spread": 0.2, "who": "accent", "ease": "snap", "to": {"weight": 300, "width": 40, "tone": "#e8432e"}}, {"end": true, "secs": 0.3, "spread": 0, "by": "all", "ease": "in", "to": {"y": -1.1, "slot": true}}]}
{"play": [{"by": "letter", "tall": "1 + 1.4 * pulse(k * 8, t * 7, 1.6)", "around": "bottom"}]}
{"play": [{"by": "letter", "weight": "500 * exp(-click * 5)", "width": "30 * exp(-click * 5)"}]}
{"play": [{"by": "letter", "x": "d = length(mx, my); -mx / max(d, 0.2) * smoothstep(2.4, 0, d) * 0.7", "y": "d = length(mx, my); -my / max(d, 0.2) * smoothstep(2.4, 0, d) * 0.7"}]}
{"play": [{"by": "word", "room": "snap((t - 0.35 * i) / 0.4)", "alpha": "smoothstep(0.1, 0.4, t - 0.35 * i)"}]}
{"steps": [], "play": [{"by": "word", "alpha": "step(0.18 * word, t)", "size": "1 + 0.12 * exp(-(t - 0.18 * word) * 14)"}]}
