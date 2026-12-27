# text

The op `text` makes words on the picture. `words` holds everything about how they look, stand and move. Give only what you want different from the usual value. There is no list of allowed looks: think of what the words mean, then find a movement that says it. "Fast" stands there at once, "room" opens up, "together" closes in from two sides.

What looks right today, and what looks fifteen years old:

- Flat colours, two or three in the whole film. No shine, no metal, no gold, no glow, no bevel, no long shadows, no rainbow runs.
- One family of letters in two sizes that lie far apart. Heavy, wide and close together (`space` -0.03, `leap` 0.86), or small and quiet. Nothing in the middle.
- Large words fill the picture: `size` 0.3 to 0.6, or `fill`. A single word at a time may be larger than you dare.
- They arrive fast and rest: 0.3 to 0.6 seconds with `ease` "snap" or "out", then nothing moves, or the whole text comes closer by 4 to 8 percent until the cut. They leave in 0.15 to 0.35 seconds, or are simply cut.
- Letters change their weight and width, take room from each other, come out of their own line. They do not bounce, spin or swing, unless the user asks for something silly.
- When a second sentence replaces the first, let what is the same stay and change one line.
- Something causes it: a click, a cut, the moment a page opens. Start the text there.

The keys of `words`:

- `like`: a whole ready-made text to begin with. `style`: ready-made letters with their ground. `motion`: a ready-made movement. list_looks with "texts" names them all. What you write beside them is laid over them. Its groups: interface (chat bubbles, a prompt being typed, ticks, keys, a search list, hand-drawn circles), layout (one word stays, words that join the line, a full wall), moving (cards, dominoes, a stamp, words that act out what they say), screen (letters that react to the pointer and to clicks), material (sewn, torn, printed, burning), lit (lamps, neon, shadows), apart (petals, sand, smoke), deep (around the window, a flag, a tunnel). Those that list_looks calls made go beside `words`, as `made`.
- `face`: `font` rounded (the usual, any weight and width), classic (serifs), typewriter, poster; `weight` 100 to 1000; `width` 25 to 151, 100 is usual; `slant` 0 to 10; `round` 0 to 1 for round ends; `size` the height of a letter's square in parts of the short side of the picture: 0.06 small, 0.13 usual, 0.24 large, 0.5 one word that fills it; `space` between letters; `leap` line height; `case` typed, upper, lower; `side` left, middle, right; `fill` true makes every typed line as large as the room is wide; `block` true makes them all equally long by stretching the letters.
- `ink`: `alpha` 0 to 1 how much of the letters is seen, `light` 0 to 2 how bright they are, 1 is usual; `tones` one to four colours, `angle`, `over` what they run across: all, line, word, letter; `hollow` with `rim` 0 to 1 for outlines; `shadow` 0 to 1, best 0 on a flat ground; `stuff` what the letters are made of, see "texture".
- `accent`: the same for words in *stars*: `tones`, `weight`, `width`, `slant`, `hollow`, `size` (1.2 is a little larger), `font`.
- `back`: something under the words: `kind` none, all, line (a strip for every line), word, accent (a marker), under (a line below), side (an upright line beside all of it); `tone`, `alpha`, `round`, `pad`.
- `behind`: what the picture does: `tone` covers it with a flat ground of that colour, `much` 0 to 1 how far; `dark`, `soft`, `back`, each 0 to 1, darken, blur and step it back.
- `spot`: `at` [x, y] of its middle, `wide` the most it may take of the width, `turn` and `lean` [back, sideways] in degrees, `path` straight, arc, circle, wave with `bend`, `hold` picture, or window to lie on the recorded window and move with it.
- `show`: together, or word or line: one after the other in the same place.
- `marks`: shapes that belong to the words, such as bubbles, carets, ticks, arrows and frames, see "marks".
- `from`, `steps`, `waves`, `play`: the movement, see "movement". `warp`, `air`: bending the text and drawing around it, see "texture".
- `echo`: `many` copies, each `x`, `y`, `z` letter heights on, `lag` seconds late, `fade` weaker, `hollow`, on `both` sides. `trail` 0 to 1: copies that follow what moves.
- `finish`: a list of {look, much, when}. `look` picture: the video is seen only inside the letters. glass, liquid, dots, pixels, lines, glitch, split, ripple. `when` always, coming, leaving, ends, bursts, or turns: while one word or line gives way to the next.

In `text`, a new line starts a new line, words in *stars* take the accent, and `{0>128}` counts up to 128.

Words must be easy to read. Light words on a light page need `behind` with a `tone`, or `dark` 0.5 and `soft` 0.3. Two to five words at a time. After an edit look at the text with see, once while it comes and once at rest.

Good ones to begin with:

{"style": "poster-red", "motion": "grow-tall"}
{"style": "tight", "motion": "line-up", "spot": {"at": [0.5, 0.72]}}
{"like": "words-in-a-row"}
{"face": {"weight": 850, "width": 118, "space": -0.03, "leap": 0.86, "size": 0.3}, "ink": {"tones": ["#17130f"], "shadow": 0}, "accent": {"tones": ["#e8432e"]}, "behind": {"tone": "#f3eee4"}, "motion": "wide-open"}
