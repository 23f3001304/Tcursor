# objects

An object is one thing of the recording that has been marked: a button, a card, a chart, the person in front of the webcam. Any effect can then be for it alone, or for everything but it. That is how a film directs the eye without an arrow: one thing keeps its colour while the room goes grey, a word stands behind the speaker's head.

Find it with `find_object`, always before you use it:

- On the screen, take the box from look_at_screen, or give the `words` on it. Cards, buttons, charts and windows have straight sides, so a box is exact; its round corners are read off the picture. It goes along when the page scrolls.
- The person: `of` camera, nothing else. Hair and hands are kept, so leave `grow` and `soft` at 0 to 4 there.
- A thing with a shape of its own, such as a shoe in a photo or a logo: one of `points` in its middle finds all of it, two when it lies on a card or a page, and `not` for what must stay out.
- Look at the picture in the answer. If a corner is missing or something else is lit, call it again with the `id`. If the models are not there, only boxes on the screen work: use them, and say in `finish` that the user can fetch the rest under On.

`only` belongs to look, effect, text and graphic: {"object": "o1", "rest": false, "soft": 0, "grow": 0, "reach": 0}. In pixels of a picture 1080 high.

- `rest` false: only the object has the effect. `rest` true: everything but the object has it.
- Text and graphics with `rest` true stand BEHIND the object. Make the letters so large that the object covers a part of them and the word can still be read: 0.4 to 0.7 of the width, one short word, the head between two letters.
- `soft` is the change at its edge: 0 to 2 for dots, lines and colours, 20 to 90 for light and blur. `grow` 4 to 10 leaves a little air around a card.
- `reach`, with `rest`: only so far around the object, 80 to 200 for a glow or for grain around one card. A glow cannot be seen on a white page: there, make the rest darker as well.
- An effect that moves the window, such as tilt, moves the object alone out of the page, with a shadow, or with `rest` the page around the object that stands still.
- On a cut, `rest` true lets the object stay while everything else changes over, and it becomes what it is in the next part at the end. For the same button, title or product in both parts.
- The op mark: "kind": "spotlight" with "object" keeps the light on it, wherever the pointer is.
- In a graphic, a picture part shows the object cut out: `asset` "@screen" (the recording), "@cam" (the webcam) or "@7.2" (the recording standing still at 7.2 s) with "only": "o1". `line` and `thick` draw an outline around it, `shade` 0 to 1 throws a shadow. Put a box of one colour behind it.
- From one graphic into the next with carry ("drawing"), a cut-out travels like any other part. "part": "@screen" lifts it off the page from the very place it has there, which is the best beginning for a chart or a card. One object turns into another by melting.
- Graphics that go on into each other are for the same object with `only`, or none of them is: a change of one is a change of all, and a new one that differs is refused, because what goes over would jump from behind the object to the front. A text of the op text cannot be carried, words in a graphic can.
- In a scene there is no object, so `only` is refused there. A picture part of "@7.2" with "only" shows one in it.

What looks like a studio made it: one object at a time, for 2 to 5 seconds. The effect for the rest is strong and plain (grey, dark, dots, one flat colour), the object is left alone. Two effects may share an object: the room dark, and a light close around it. Not good: an outline on a moving page, an effect on the object that makes its words hard to read, three objects at once.

Whole ops, with o1 a chart, o2 a button, o3 the speaker:

{"do": "text", "from": 1, "to": 5, "text": "Tides", "words": {"face": {"weight": 850, "size": 0.5}, "ink": {"tones": ["#ffffff"], "shadow": 0}}, "only": {"object": "o3", "rest": true}}
{"do": "effect", "from": 6, "to": 9, "made": {"name": "All else grey", "on": "picture", "come": 0.35, "go": 0.3, "parts": [{"pixels": {"red": "mix(red, bright, 0.94)", "green": "mix(green, bright, 0.94)", "blue": "mix(blue, bright, 0.94)", "gain": "0.78"}}]}, "only": {"object": "o2", "rest": true, "grow": 4}}
{"do": "effect", "from": 6, "to": 9, "made": {"name": "Dots around it", "on": "picture", "tones": ["#10213a", "#f4efe4"], "come": 0.35, "go": 0.3, "parts": [{"pixels": {"with": "d = 0.0055; gx = floor(x / d); gy = floor(y / d); q = step(dither(gx, gy), smoothstep(0.08, 0.86, bright))", "x": "mix(x, (gx + 0.5) * d, p)", "y": "mix(y, (gy + 0.5) * d, p)", "paint": "1", "tone": "q", "show": "p"}}]}, "only": {"object": "o1", "rest": true}}
{"do": "effect", "from": 7, "to": 9.5, "made": {"name": "Glow", "on": "picture", "tones": ["#7fd8ff"], "come": 0.3, "go": 0.4, "parts": [{"pixels": {"glow": "0.85", "tone": "0", "show": "p"}}]}, "only": {"object": "o2", "rest": true, "reach": 120}}
{"do": "graphic", "from": 7, "to": 10, "art": {"say": "The chart cut out", "size": [1920, 1080], "parts": [{"kind": "box", "x": -4, "y": -4, "w": 1928, "h": 1088, "fill": "#ff5a36"}, {"kind": "picture", "asset": "@7.2", "x": 260, "y": 190, "w": 1400, "only": "o1", "line": "#ffffff", "thick": 12, "shade": 0.8}]}}
{"do": "effect", "from": 12, "to": 12.8, "like": "swing", "only": {"object": "o2", "rest": true}}
{"do": "mark", "kind": "spotlight", "from": 14, "to": 17, "object": "o1", "dim": 0.6}
