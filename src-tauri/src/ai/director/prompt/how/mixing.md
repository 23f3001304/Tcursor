# mixing

A strong picture is rarely one ready-made thing. It is a form, a layout, a treatment, a movement and a change-over, one of each, that fit the subject and each other.

- Form: what the message is made of. A chart, a photo, one word, an interface, a map of steps, a model.
- Layout: how the sheet is divided.
- Treatment: what the surface is like. A look from "styles" over all of it or over the photo alone, a run of two colours, paper, dither. One, at most two.
- Movement: one idea for the whole picture. It is drawn, it is dealt out, it turns, the camera travels. The parts vary it, they do not each bring their own.
- Change-over: how it leaves, made out of something that is in it: the bar that grows over the picture, the circle that opens. See "cuts".

The one rule: before you draw a page, look it up with `find_design`. Take one of each kind, the unusual one on one axis only and the plain one on the others. A wild layout wants a quiet chart; a bare chart can stand a rough treatment.

- It knows over 170 forms, 40 layouts, 25 treatments and 25 movements, each as a drawing that works on wide, tall and square pictures.
- Ask with the question that the picture answers: {"words": "where do users drop off"}. With "kind" you get one sort: {"words": "a photo and three numbers", "kind": "layout"}. "kind" alone names all of them.
- Take a whole one, {"key": "towers"}, or one of each mixed: {"key": "towers, two-thirds, two-inks-on-cream, dealt-out"}. You get the op `graphic`, ready. Some layouts take only a photo; the tool says so.
- Make it yours before you apply it: your rows, your headline, your photo in "side" and "small", and one thing that only this subject has. A page that still says what its example said is a mistake.
- In one film: each form once, no layout twice in a row, one treatment from the first picture to the last. Each form names its main mark, the part that may go on into the next picture.

A graphic in a graphic. A part of the kind "graphic" holds a whole one in `art`: {"id": "left", "kind": "graphic", "x": 0, "y": 0, "w": 800, "h": 900, "art": {"like": "donut", "data": ..., "parts": ...}}.

- It takes everything the op `graphic` takes in `art`, also `like`. Its ids are its own. Its seconds begin when its part comes, so "come": {"at": 2} starts the whole of it later.
- A ready-made one in it stands on the ground of the outer one and wears its style. Say `style` and `behind` {"tone": "ground", "much": 1} to make it a panel with a world of its own.
- It is shown whole in its box. `clip` true fills the box and cuts off the rest, with `round` corners. It keeps its shape, so give a wide one a wide box.
- To change one later: "parts": {"left": {"art": {"data": ...}}}. To take its title away because the outer one has its own: "art": {"parts": {"title": null}}.
- Letters become smaller with it. A chart of 1600 units in a box of 800 has letters half as large, so raise its `size` or give it fewer rows. `check` names what is too small.
- With `many` and "data" it stands once for each row, and {name} and {v} in it are those of the row.

Layouts you draw yourself, on a sheet of 1600 by 900 (x, y, w, h):

- Bento: panels with 20 between them, one twice as large as all others: 20, 20, 1030, 860 and 1070, 20, 510, 420 and 1070, 460, 510, 420.
- Diptych: two halves with one difference, in the same place in both.
- Overlap: a photo, a card over its lower corner, a seal over the corner of the card. Three depths, three sizes, about 1 : 2 : 5.
- Ladder: the same thing three to six times, each smaller and paler than the last, up to the edge.
- Ring: the subject in the middle, its parts around it, the names on the outside.
- Frame in a frame: the whole picture shrinks into a window of the next one.

What fits together:

- A chart with a photo of what it counts: the photo large and dark, the chart over it in white with one accent.
- A chart as a part of the subject: bars as shelves, a line as the edge of a hill, a ring around the round thing in the photo.
- Two charts only when the second one answers the question the first one raises. It comes when the first is read.
- A small seal, a year or a note beside a large thing. Never two large things of the same size.
- Text effects for the one word that matters, plain letters for the rest.

What does not: three styles in one picture, two charts with different scales side by side, a panel nobody has the time to read, more than four panels, a treatment over numbers and small letters.

Whole ones:

{"say": "Sold out, with the photo and the numbers", "size": [1600, 900], "fit": "cover", "style": "paper", "behind": {"tone": "ground", "much": 1}, "parts": [{"id": "photo", "kind": "picture", "asset": "@photo-bowls", "x": 0, "y": 0, "w": 640, "h": 900, "clip": true, "come": {"how": "wipe", "secs": 0.7}}, {"id": "title", "kind": "words", "text": "Sold out\nby spring", "x": 730, "y": 190, "side": "left", "size": 150, "leap": 0.95, "space": -0.03, "come": {"how": "soft", "at": 0.3, "each": 0.1}}, {"id": "chart", "kind": "graphic", "x": 730, "y": 370, "w": 800, "h": 450, "art": {"like": "columns", "data": {"rows": [["January", 40], ["February", 72], ["March", 98]]}, "parts": {"title": null, "source": null}}, "come": {"how": "fade", "at": 0.9, "secs": 0.3}}, {"id": "seal", "kind": "graphic", "x": 500, "y": 590, "w": 270, "h": 270, "art": {"like": "badge"}, "come": {"how": "none", "at": 2.4}}]}
