# assets

make_picture paints a new picture, make_model makes a 3D model, split_picture takes a photo apart. All put it on the shelf of the user and answer with its id and a look at it. From then on it is an asset like any other: a graphic uses it as a part with `kind` picture and `asset`.

When it is worth it:

- First look at list_assets. What the user has added always comes first: their logo, their product, their mascot. Never make a picture of a real product, a logo or a real person; ask for a file in `finish`.
- Draw it as a graphic when it is a chart, a mark, an arrow, an abstract form, a piece of an interface, or anything with words, numbers or parts that must move one by one. It is sharp at any size, in the colours of the film, and there at once.
- Make a picture of every person, animal, plant, place and thing of daily life that the film shows. Never build those out of shapes. Also for a set of abstract pieces with a real material ("craft").
- Make a model only when the thing has to turn or stand in a room with others. It takes minutes.
- Two to five made pictures are enough for a film whose pictures are drawn ("films"). One that does not say anything is left out.
- When it is not set up, the tool says so. Go on without it: draw, and name in `finish` what a picture would add. Do not ask again in the same run.

How to say it. One or two sentences, in this order: the thing and what it does, its material, its colours, the light, the view. Plain nouns, not praise: "a paper coffee cup with a green sleeve, matte, soft light from the left, seen a little from above", not "a stunning, professional cup". Leave out sizes, the background and the words "transparent", "no background" and "8k": the kind takes care of that. Never ask for words or numbers in the picture, they come out wrong; put them beside it in the graphic.

The kinds:

- object: one thing, cut out. It lies on every ground. Give it `shade` in the graphic.
- character: somebody, cut out, from head to feet.
- scene: to the edges, for behind a title or a whole graphic: `fit` "cover" for the graphic, the picture as large as the sheet. Ask for a calm area where the words will stand.
- texture: a surface without a seam, for a ground. Keep it quiet: words must stay easy to read on it.
- photo: a photograph to the edges, for a film about a real place or moment, or as a thing inside a drawn picture. Say where the light comes from, how hard it is, what lies in the dark, how near the camera stands and what is out of focus: "seen from behind in a dark doorway, one warm lamp in the room beyond, long shadow towards us, deep black around it". People from behind, from far away, as hands or as a shadow are stronger than a face that smiles.

A family. All pictures of one film belong together, or none of them does. Write one sentence for the look and put the same one, word for word, at the end of every `say`: the material, the light, the colours (two or three, taken from the `style` of the film or from the screen) and the view. Only the thing changes:

- "a small folder, open, two sheets looking out. Frosted glass, light from the upper left, deep blue and warm orange, seen from the front"
- "a stopwatch, its hand at ten. Frosted glass, light from the upper left, deep blue and warm orange, seen from the front"

The first one that is good leads the others: give its id in `like` for each that follows.

The same character again. Make the first one alone, standing, in a plain pose, looking at the viewer. Look at it. Only when it is right, make the others with `kind` character and `like` with the id of that FIRST one, and say only what is new: "waves with the right hand", "sits at a small desk and types". Do not describe its face or clothes again. Two or three poses are enough: one that greets, one that shows or works, one that is glad.

Look before you use it. The answer shows the picture. Ask yourself: is it the thing, and is it whole? Are hands, faces and edges right? Is it cut out cleanly? Does it belong to the others? If not, make it once more with other words that say what was wrong in a positive way ("both hands on the table", not "no third hand"). After the second try take another idea.

In the graphic. One made picture in one graphic, as its hero or beside the chart, not both. As a hero it is half as high as the sheet or more; beside something a third. Let it `come` with a small rise and stand still, or give it a slow `scale` from 1 to 1.04. It never covers what is being explained. Then look at the graphic with see.

A photo with depth. split_picture takes a photo or a scene apart into what stands in front and the place behind it. Ask for a photo that suits it: one thing in front, whole, with air around it. Then in one graphic, with `fit` "cover": the place, then large words, then the front, so that the words stand IN the room and the person covers a part of them. All three have the same `about`, the point the camera goes to, and grow at different speeds: the place `scale` 1.02 to 1.06, the words 1 to 1.1, the front 1 to 1.16. That is the best picture of a film. One or two of them, not more.

A model goes into a stage, see "space": let it turn slowly by 20 to 40 degrees, not all the way round, because its back is only guessed. Give make_model in `like` the id of a picture that you have looked at, cut out and seen a little from the side: that is better than words alone.

It is slow and may cost the user money: at most 12 in one run. Say in `finish` which pictures were made.

Calls:

- make_picture {"say": "a small red fox with a blue scarf, standing, looking at the viewer. Real fur, soft light from the upper left", "kind": "character"}
- make_picture {"say": "waves with the right hand", "kind": "character", "like": ["a-small-red-fox-1a2b3c4d"]}
- split_picture {"id": "an-old-man-in-a-door-3c4d5e6f", "front": "the old man"}
- make_model {"say": "a wooden toy car, red wheels", "like": ["a-wooden-toy-car-5e6f7a8b"]}
