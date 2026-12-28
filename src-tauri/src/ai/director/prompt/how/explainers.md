# explainers

An explainer answers one question that somebody really has. Read films first.

Its order: the question, or something odd that everybody has seen (2 to 5 s). Why it is not simple, or what goes wrong without it. How it works, in three to five steps, each built on the one before. What follows from it. Then the first picture again, now understood.

Write the text first, spoken or on the screen: short sentences, one thought in each, no word that has not been explained. A voice carries it best: read voice, let speak say the text, and set every picture to its word. Then one picture for each sentence, and it does what the sentence says at the moment it is said. If a picture would fit the sentence before just as well, it is decoration.

- One thing goes through the whole film: a letter that travels, a drop, a coin, a message. The viewer follows IT, and never has to look for the place again.
- One colour for the thing the film is about, one for what stands against it, everything else pale. A colour keeps its meaning to the end.
- From large to small: the whole, then one part opens and the camera goes in; its inside is the next picture. Then back out, in the same way.
- Comparisons that one can see: not "400 terabytes", but a stack beside a thing whose size everybody knows. Only true ones, made of numbers that were given to you.
- Show the wrong way too, for a moment, and let it fail. Then the right one.
- Names stand beside the thing with a thin line, short, and leave when they have been read. The large figure stands apart, at the lower left, and counts.
- A process is a line with stations: draw it on one sheet, let the camera run along it, and step back at the end to show all of it.
- Things with an inside, machines, houses, layers: solid bodies, read space. Amounts: charts. Connections: links between tiles. Thoughts and rules: paper and letters.

Pace: 2 to 4 s for one picture, always something that changes in it. After every step half a second of rest. In the middle one long flight or one large surprise.

When there is a recording, it is one of the pictures: the place where the thing can be seen for real. In a card on the sheet, with the part that is spoken of marked.

Without a voice the sentences are on the screen, one at a time, 0.3 s for each word and at least 1.5 s. The quiet ones keep one place, below or beside the picture; the two or three that carry the film are the picture themselves, large, with nothing else to look at. With captions or a voice there are only single words and names on the screen, not the sentence again.

An example of how such a film is written, "Why does a message arrive in one piece?":

1. A letter lies on the sheet. It is torn into nine numbered pieces. "Every message is sent in pieces."
2. The camera goes back: the pieces fly over a net of dots, each on its own way, one takes a long way round. "Each one finds its own way."
3. At the other side they arrive as 3, 1, 7. A gap stays, where 5 should be. "Some are late. Some get lost."
4. A small hand goes back along the line and brings 5. "What is missing is asked for again."
5. The pieces close to the letter from 1, a tick on it. "Only then you see it."

{"say": "Pieces find their own way", "size": [1600, 900], "fit": "cover", "behind": {"tone": "ground", "much": 1}, "view": [{"on": [0, 0, 1600, 900], "drift": 0.02}], "parts": [{"id": "way1", "kind": "path", "d": "M200 450C500 100 1100 100 1400 450", "line": "line", "thick": 5}, {"id": "way2", "kind": "path", "d": "M200 450C600 450 1000 450 1400 450", "line": "line", "thick": 5}, {"id": "way3", "kind": "path", "d": "M200 450C400 800 1200 720 1400 450", "line": "line", "thick": 5}, {"id": "one", "kind": "box", "x": -40, "y": -40, "w": 80, "h": 80, "round": 18, "fill": "accent", "along": "way1", "way": "smoothstep(0.5, 1.9, t)"}, {"id": "two", "kind": "box", "x": -40, "y": -40, "w": 80, "h": 80, "round": 18, "fill": "accent", "along": "way2", "way": "smoothstep(0.7, 1.7, t)"}, {"id": "three", "kind": "box", "x": -40, "y": -40, "w": 80, "h": 80, "round": 18, "fill": "accent", "along": "way3", "way": "smoothstep(0.9, 3.0, t)"}, {"id": "said", "kind": "words", "text": "Each one finds its own way", "x": 800, "y": 800, "size": 72, "weight": 700, "come": {"how": "soft", "at": 0.3, "secs": 0.4, "each": 0.1}}]}
