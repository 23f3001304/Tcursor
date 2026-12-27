# marks

`marks` in `words` is a list of up to 8 shapes that are drawn with the letters: a bubble behind each line, a caret behind the last letter, a tick beside it, a frame around everything. They go where the words go, and they come and leave with them.

- `shape`: box (the usual; rounded with `round`), ring, line, corners (of a frame), cross, tick, arrow (to the right), wave, scribble (a loop drawn by hand), hand (the arrow of a mouse, its tip in the middle).
- `by` letter, word, line or all: one for each of them; `who` picks some, as in "movement". For accent without a word in *stars* it takes the last word.
- `tones` its colours, else those of the letters; `front` true draws it over the letters; `holds` true shows its letters only inside it; `shadow` 0 to 1.
- Formulas, all in letter heights from the middle of its part: `x`, `y`; `wide`, `high`, else as large as the part; `turn` in degrees; `round` of the corners; `rim` how thick its line is, a box or ring without one is filled; `part` 0 to 1 how much of the line is drawn; `alpha`, else that of its letters; `tone` 0 to 1 which colour.

They know everything that `play` knows without `pw`, `j` and `jn`, and: `w`, `h` how large the part is right now, `rows` how many of its lines have begun, `p` how much of its letters is there, `tip_x`, `tip_y` where the last letter that is there ends, `counted` 0 to 1 how far a number has counted.

A bubble is a box a little larger than its line: "w + 0.9" wide and "h + 0.7" high. A caret stands at "tip_x + 0.1". Something that is drawn has "part": "snap((t - 0.8) / 0.4)". A line to the pointer lies at "mx / 2", "my / 2", is "length(mx, my)" wide and turned by "atan(my, mx) * 180 / pi". Leave more room between the lines with `leap` 1.5 to 2 where every line has a box.

Whole examples of `words`:

{"face": {"size": 0.1, "weight": 600, "leap": 1.8}, "ink": {"tones": ["#ffffff"], "shadow": 0}, "marks": [{"by": "line", "tones": ["#1f6feb"], "wide": "w + 1", "high": "h + 0.75", "round": "0.7", "shadow": 0.4}]}
{"from": {"alpha": 0}, "steps": [{"secs": 0.01, "spread": 1.4, "ease": "ticks"}], "marks": [{"tones": ["#e8432e"], "x": "tip_x + 0.1", "y": "tip_y", "wide": "0.07", "high": "1", "alpha": "step(0.4, fract(t * 1.2))"}]}
{"marks": [{"by": "word", "who": "accent", "shape": "scribble", "tones": ["#e8432e"], "wide": "w + 0.6", "high": "h + 0.6", "rim": "0.06", "part": "snap((t - 0.9) / 0.6)", "front": true}]}
{"spot": {"at": [0.76, 0.2], "wide": 0.36}, "face": {"size": 0.08}, "marks": [{"shape": "line", "x": "mx / 2", "y": "my / 2", "wide": "length(mx, my)", "turn": "atan(my, mx) * 180 / pi", "rim": "0.05"}, {"shape": "ring", "x": "mx", "y": "my", "wide": "1.2", "high": "1.2", "rim": "0.05"}]}
