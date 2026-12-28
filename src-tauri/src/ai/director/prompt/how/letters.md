# letters

Words inside a drawing (kind `words`) can do more than stand there. Use this for lines that carry a film: a title, a promise, a prompt somebody types.

Cut, for the rounded font: `weight` 100 to 1000, `stretch` 25 to 151 percent of the usual width, `slant` 0 to 10 degrees. All three can follow keys or a formula, and in it `u` is the place of a letter in its text, 0 for the first and 1 for the last: "stretch": "88 + 62 * sin(t * 3 - u * 5)" is a wave that runs through the word, "weight": [[0, 100], [0.7, 900, "out"]] lets it grow heavy. That is the strongest thing a single word can do: use it large, for one word, with an end where it rests. For all fonts: `space` ems added after a letter (-0.03 for large words), `leap` the height of a line in ems. `font` can also be italic, a warm book italic, and hand, a felt pen; both are light unless `weight` is 600 or more.

One word that is different: put it in *stars* in `text` and say in `star` what is different about it: `font`, `weight`, `stretch`, `size` (1.08 makes an italic as tall as its bold neighbours), `fill` (also a run of colours). `mark` is the colour of a felt pen that runs over it, `at` seconds after the words came, in `secs`. One such word in a line, the one the sentence is about. Without `star` a star is only a star.

Around a circle: `ring` is its radius from the middle at x, y. Above 0 the line begins on top and is read from outside, below 0 it stands on the lower half. `turn` lets it run, "t * 20". A line that is about as long as the way round, 6.28 times the radius, closes by itself: say it twice or three times with a dot between, for a seal, a record, a wheel.

How words come and go, in `come` and `go`:

- One word after the other: `each` seconds between them, with any `how`. "soft" with `secs` 0.45 and `each` 0.15 lets each word clear out of a blur: calm, for a quiet film. "up" with 0.08 is brisk. "rise" lifts each word out of its line. "pop" is for something silly.
- "type": letter after letter, at the uneven pace of a hand; about 14 letters a second. With `go` "type" it is deleted from its end. `caret` 1 shows where the next letter goes; it stands while somebody types and blinks when nobody does. An empty `text` with a `caret` is a field that waits.
- Braces are filled in: {0>128} counts, {t:1} is a formula, {1962>2026:plain} has no comma, for a year. For a real one, as in code, write it twice: {{ and }}.
- A `text` of its own for every state: let the old line leave with "soft" while the next one is already coming, 0.1 to 0.2 seconds apart. Never leave the picture empty between two lines.

Somebody types into a field: a box with the words in it at `side` left, the caret, then the button is pressed (its "scale" [[1.9, 1], [2.0, 0.92], [2.15, 1]]) and the text leaves upwards as a message. What was typed must be readable for half a second before anything happens.

Three ways to set a line, choose one for a film and stay with it:

- Loud: weight 850, `space` -0.03, one word at a time or two, as large as the picture is wide.
- Quiet: font classic, weight 400, 90 to 130 units high, in the middle of much empty room, words out of a blur.
- Mixed: weight 700 with one word in italic, or one word by hand.

{"say": "A quiet line that clears word by word", "size": [1600, 900], "fit": "cover", "parts": [{"id": "line", "kind": "words", "text": "Everything in one place", "font": "classic", "weight": 400, "size": 120, "x": 800, "y": 450, "come": {"how": "soft", "at": 0.1, "secs": 0.45, "each": 0.15}, "go": {"how": "soft", "secs": 0.3}}]}
{"say": "A bold line with one word in italic, marked by a felt pen", "size": [1600, 900], "fit": "cover", "parts": [{"id": "line", "kind": "words", "text": "Notes that *answer back*", "weight": 750, "size": 140, "x": 160, "y": 250, "w": 1280, "h": 400, "star": {"font": "italic", "size": 1.08, "mark": "#ffd84d", "at": 0.7, "secs": 0.8}, "come": {"how": "up", "secs": 0.45, "each": 0.08}}]}
{"say": "A wave of width runs through a word, then it stands", "size": [1600, 900], "fit": "cover", "parts": [{"id": "name", "kind": "words", "text": "motion", "x": 800, "y": 450, "size": 380, "weight": "480 + 420 * (0.5 + 0.5 * sin(t * 3.4 - u * 5)) * (1 - smoothstep(1.8, 2.6, t)) + 340 * smoothstep(1.8, 2.6, t)", "stretch": "100 - 60 * sin(t * 3.4 - u * 5) * (1 - smoothstep(1.8, 2.6, t))", "come": {"how": "fade", "secs": 0.2}}]}
{"say": "Somebody types a question", "size": [1200, 200], "parts": [{"id": "field", "kind": "box", "w": 1200, "h": 200, "round": 100, "fill": "#ffffff", "shade": 0.5}, {"id": "typed", "kind": "words", "text": "Plan a weekend in Lisbon", "side": "left", "x": 90, "y": 100, "size": 64, "weight": 450, "fill": "#1b1a18", "caret": 1, "come": {"how": "type", "at": 0.4, "secs": 1.7}}]}
{"say": "A seal with words that run around it", "size": [600, 600], "parts": [{"id": "disc", "kind": "oval", "x": 20, "y": 20, "w": 560, "h": 560, "fill": "accent"}, {"id": "round", "kind": "words", "text": "made by hand - made by hand -", "x": 300, "y": 300, "ring": 222, "size": 58, "weight": 600, "fill": "#ffffff", "turn": "t * 20"}, {"id": "word", "kind": "words", "text": "New", "x": 300, "y": 296, "size": 150, "weight": 680, "fill": "#ffffff"}]}
