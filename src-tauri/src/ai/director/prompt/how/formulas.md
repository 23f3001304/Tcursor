# formulas

A formula is a sum in one line, such as "sin(t * 3) * 0.2". Steps with a name may come first, each closed with a semicolon, and the last one is the result: "d = length(x, y); fill(d - 0.2)". No other sentences, no loops, no brackets of other kinds.

- + - * / % ^ and < > which give 1 or 0; `pi`, `tau`.
- if(a, then, else), sin, cos, tan, atan(y, x), abs, sign, floor, ceil, round, fract, sqrt, exp, log, pow(a, b), mod(a, b), min(a, b), max(a, b), clamp(a) to 0..1, clamp(a, low, high), mix(a, b, share), step(edge, a), smoothstep(from, to, a), length(x, y).
- rand(a, b): a fixed chance 0 to 1 for whole numbers. noise(x, y), fbm(x, y): soft clouds 0 to 1 around 0.5, fbm with fine detail.
- From 0 to 1 while the value goes from 0 to 1: out(a) fast and then rests, into(a) slow and then fast, snap(a) both ends slow and the middle very fast, ease(a) soft. Also spring(a), bounce(a). They stay at 0 before and at 1 after.
- one_of(i, a, b, c): the first value for 0, the second for 1, up to eight, then from the beginning. shuffled(i, n): the place of `i` in a fixed chance order of `n`, 0 to 1.
- pulse(a, at, wide): 1 where a is `at`, down to 0 at `wide` away.
- Shapes: box(x, y, half width, half height, corner) and seg(x, y, ax, ay, bx, by) say how far a point is from an edge, negative inside; fill(distance) is 1 inside with a clean edge, fill(distance, soft) with a soft one. rot_x(x, y, a), rot_y(x, y, a): the point after a turn in radians.
- Print: dither(column, row) a threshold 0 to 1 for whole numbers; cells(x, y) how far the middle of the nearest cell is, cell(x, y) its chance; glyph(how full, u, v) a machine sign.
- Only for the picture in effects: red(x, y), green, blue, lum(x, y) its brightness, word(x, y) how much of a letter is there, next(x, y) the brightness of the next clip. A third value looks at a circle of that size around the place.
- With a `word`: letter_at(i, u, v) how much ink of letter `i` there is when it is stretched over 0 to 1, word_hole(x, y) 1 in its largest hole.
- Around the letters of a text: ink_edge(x, y, far) the distance to their edge, negative inside, measured up to `far`: outlines, rings, peeling, melting. ink_soft(x, y, wide) how much ink lies around, for glows and soft shadows. ink_most(x, y, ax, ay) the most ink on the way to a second point, for drips and hard shadows, ink_mean(x, y, ax, ay) the average on it, for light and smears.

Chance that should change in time takes a step of the clock: rand(i, floor(t * 12)). Never use a step name that is already known, such as `x`, `t`, `p` or `lean` of a knob.
