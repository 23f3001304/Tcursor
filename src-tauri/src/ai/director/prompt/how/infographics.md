# infographics

A picture of the data that turns into the next one. Take a ready one below when it fits and change its rows and words, or make your own.

The craft, in order:

1. Claim, proof, what follows. The headline is a finding ("Nearly all the water on Earth is salt"). The picture proves it. Then the same marks move and answer the next question ("Of the 25 dots that are fresh, 17 are frozen"). Nothing is swapped: every mark travels to its new place, and the first headline stays until the second one comes, half way through the move.
2. True scale and density. A mark for every thing: 1,000 dots, 365 days, 24 x 60 minutes. Lengths, areas and gaps follow from numbers.
3. Five sizes with large steps, on 1600 x 900: hero number 200 to 420, headline 64 to 104, values 40 to 76, names 26 to 30, notes 22 to 24. Nothing under 22. Hairlines 1.5, ticks and small figures in even rows (`even`), a scale, a unit, a source line.
4. Names stand on the thing they mean, in its colour or `ink`, with a hairline where there is no room. Never in a box or a pill, never in a list of colours at the side.
5. One accent, for what the headline speaks of. All else is `ink`, `quiet`, `rest`, `line`. `second` only for its opposite.
6. Composition: left edge at 90, the subject 60 to 120 % of the height, off the middle, some of it cut by the edge, one large empty area. Not centred, not in a card.
7. No drawn people, animals, houses, clouds. No empty decoration.
8. Time: 7 to 12 s. The marks come in the order of the data in 1.5 to 2.5 s, stand 1.5 s, change for 1.8 to 2.4 s in all with small delays, then rest 2.5 s. `view` [{"at": 0, "drift": 0.004}] keeps the page alive. No pops, no bounces.
9. Only numbers from the user, the captions or the screen. The rows here are examples.

What the drawing knows for it:

- `fit` "page": the sheet has the shape of the picture, the short side is 900. Place by the words `wide` and `high`; one drawing then works for all shapes, with a beat "up": "high > wide" and mix(for wide, for tall, up).
- `beats`: numbers with a name for all formulas: {"turn": [[4, 0], [6, 1, "even"]]}. Let all marks follow one beat. late(turn, i / n, 0.6) is its own share for each mark: 0 sets off first, 1 last.
- `many` {"data": "rows", "units": 1, "lay": "still"}: a mark for each unit of each row, up to 2,400; `tone` is the colour of rows that have none. Then q = row_at(i) is its row and i - upto(q) its place in it.
- The table: val(row, column), also between two rows; flow(row, column) the same as a soft curve; upto(row) the sum before it; rank(row) its place when the largest is first; ahead(row) the sum of those before it in that order; top(column), low(column), highest, lowest, rows, cols. Columns count from 0.
- `curve` with three formulas is a band: across, its upper and its lower edge.
- `fill` {"tones": ["rest", "accent"], "at": "turn"} is one colour that changes. land(east, north) is 1 on land.
- Words: `level` "top" hangs them from y, `even`, `leap` 1 for headlines, {v:0} with 0 digits, {v:0000} a year without a comma. come "rise" for headlines. When the second comes at 4, alpha "1 - clamp((t - 3.65) / 0.35)" takes the first one away.

The ready ones, and what a row is: small-share (a few of a thousand, [kind, amount]), names-as-large (a list in letters as high as the number, then by a second one), slopes-turn (who overtook whom, [name, then, now, times]), strands (shares of one thing against shares of another), own-month (a number for each day of a year), ridges-meet (many rows over the same time), waves-add (small rhythms add up), map-to-globe (two places, [name, east, north]), found-then-sorted (things by year, then in order), down-to-the-floor (depths, heights, distances), one-day (a long history as one day), fall-in-time (the same thing at different speeds), same-scale (drawings go to one scale), who-came-home (single cases split into groups), light-of-a-year (a number for each hour of a year, as a landscape in space).

{"say": "Sorted out", "style": "graphite", "fit": "page", "behind": {"tone": "ground", "much": 1}, "view": [{"at": 0, "drift": 0.004}], "data": {"calls": [["Solved at once", 640], ["Called again", 260], ["Never solved", 100]]}, "beats": {"sort": [[3, 0], [5, 1, "even"]]}, "parts": [{"id": "call", "kind": "oval", "many": {"data": "calls", "units": 1, "lay": "still"}, "x": "s = late(sort, i / n, 0.6); q = row_at(i); mix(90 + mod(round(shuffled(i, n) * (n - 1)), 50) * 28.4, 90 + mod(i - upto(q), 24) * 19.5 + q * 500, s)", "y": "s = late(sort, i / n, 0.6); q = row_at(i); mix(300 + floor(round(shuffled(i, n) * (n - 1)) / 50) * 28, high - 90 - floor((i - upto(q)) / 24) * 19.5, s)", "w": "mix(16, 14, sort)", "h": "mix(16, 14, sort)", "fill": {"tones": ["ink", "accent"], "at": "sort * (row_at(i) > 1)"}}, {"id": "head", "kind": "words", "text": "A thousand calls came in last week", "x": 90, "y": 70, "w": 1300, "size": 84, "side": "left", "level": "top", "leap": 1, "alpha": "1 - clamp((t - 3.65) / 0.35)"}, {"id": "next", "kind": "words", "text": "One in ten was never solved", "x": 90, "y": 70, "w": 1300, "size": 84, "side": "left", "level": "top", "leap": 1, "come": {"how": "rise", "at": 4, "secs": 0.7}}]}

Two numbers that open into lines over time, names at their heads:

{"say": "Two shops", "style": "atlas", "fit": "page", "behind": {"tone": "ground", "much": 1}, "view": [{"at": 0, "drift": 0.004}], "data": {"shops": [["North", 40, 44, 52, 70], ["South", 60, 57, 50, 46]]}, "beats": {"open": [[2.4, 0], [4.6, 1, "even"]], "low": "high - 130", "tall": "(high - 460) / (highest - 40)"}, "parts": [{"id": "way", "kind": "line", "many": {"data": "shops", "lay": "still"}, "curve": ["90 + u * (wide - 420) * open", "low - (flow(i, u * open * (cols - 1)) - 40) * tall"], "line": "ink", "thick": "mix(3, 8, i < 1)"}, {"id": "end", "kind": "words", "text": "{name}  {flow(i, open * (cols - 1)):0}", "many": {"data": "shops", "lay": "still"}, "x": "120 + (wide - 420) * open", "y": "low - (flow(i, open * (cols - 1)) - 40) * tall", "size": 44, "side": "left", "even": true}, {"id": "head", "kind": "words", "text": "The south shop sold more in spring", "x": 90, "y": 70, "w": 1300, "size": 84, "side": "left", "level": "top", "leap": 1, "alpha": "1 - clamp((t - 3.05) / 0.35)"}, {"id": "next", "kind": "words", "text": "The north shop overtook it by summer", "x": 90, "y": 70, "w": 1300, "size": 84, "side": "left", "level": "top", "leap": 1, "come": {"how": "rise", "at": 3.4, "secs": 0.7}}]}
