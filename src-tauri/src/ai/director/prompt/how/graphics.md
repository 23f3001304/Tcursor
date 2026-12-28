# graphics

The op `graphic` puts a drawing on the picture. `art` holds it: a sheet of units with parts on it, from the bottom to the top. Parts are boxes, ovals, lines, outlines, words, icons, pictures, charts and groups. Each number may stand still, follow keys, or be a formula.

When to make one. A graphic shows what cannot be seen in the recording. Make one when a number, a list, a comparison, steps or a connection is said or asked for. Do not make one that repeats what the screen shows, and never invent numbers: use what the user, the captions or the screen say. If a number is missing, ask in `finish`, or leave it out.

What to take, by what it says:

- one number: big-number, counter-card while the recording goes on. Two numbers: face-off, change. Three: stat-row. On its way to a goal: progress, gauge.
- which is larger: bars, columns. Over time: line, area. Parts of a whole: donut, strip, waffle; people for "7 out of 10". Lost on the way: funnel. Then and now: slope. Ranking over years: race. Parts of each of several things: stacked. Two numbers for each thing: dots. Days against hours: heat.
- an order: steps, timeline, cycle. What belongs together: flow, hub, layers, venn, pyramid. Yes and no: compare, checklist.
- with depth, for a name, a win or an opening: solid-word, solid-number, solid-icon, solid-bars, podium, stairs, coins, layers-apart, orbit, trophy, sunny, solid-confetti. Read "space".
- a moment of a film, already in motion. An interface: prompt (typed, sent, answered), picked-up, switch, calling, resize, toggles, notices, browser (a page builds itself), search, calendar, app-wall, chat, together (pointers with names), code, speaking. One thing to the next with a flying camera: way-of-tiles. Many of a kind: card-wheel. A name: ring-of-shapes. A promise: soft-cloud. One thing behind many: same-shape. Time: a-day. One word: rows-of-a-word, and with letters that change shape wave-of-width, wall-that-breathes, one-pushes-the-other, each-gets-heavy. Many become one: gathering.
- an explainer or an essay: questions, chapter, year, meaning, article (print under a felt pen), photo-note, road (a story from station to station), headlines (cut-outs), then-and-now (two pictures), drive, columns-of-letters.
- a person: name-card. What somebody said: quote. A shortcut: keyboard. One spot on the screen: hand-arrow, ring-around. The seconds until something: countdown. A smile: friend, bubble, confetti, badge.

Begin with a ready-made one through `like` and change its `data`, `tones` and the parts whose words are yours. Draw freely when none of them says it: read "drawing", for charts "charts", for things with depth "space".

How it looks right:

- One message in one graphic. Its title says the message ("Editing takes the most time"), not the subject ("Time per task"). 3 to 7 bars, 2 to 4 lines, up to 4 steps.
- One accent. Only what the title speaks of wears `accent`; everything else is `ink`, `quiet` or `rest`. `second`, `third`, `fourth` only when things must be told apart.
- On a sheet of 1600 units: the hero number 200 to 430, the title 60 to 70, names 38 to 48, the source 28. Nothing smaller. Two weights are enough, such as 760 and 540.
- One left edge, equal gaps, 24 to 60 units of room around things. A third of the sheet stays empty.
- Order in time: the title first, then the frame, then the marks one after the other, the important one last. `each` 0.08 to 0.5 for marks. Each arrives in 0.4 to 0.8 s and then stands. Reading takes 0.3 s a word and 0.4 s a mark: with much to read let the next thing come when the last one has been read (`each` 1 to 2). When the last has come, all of it rests for 2 to 3 s, never over 4: then it is a slide.
- What the user has added makes it theirs, so look at list_assets first. A logo stands alone and large, or small in a corner. A product gets `shade` and a slow `scale`. A character stands beside the chart, about a third as high as the sheet, and looks at what matters.
- Data never overshoots: `ease` "over" is only for badges, cards and characters.

Where it stands:

- `behind` {"tone": "ground", "much": 1} hides the recording: for a chart or a diagram that needs all attention. {"dark": 0.5, "soft": 0.6} keeps it there, dim and blurred. Without `behind` it lies on the recording: for small things.
- `size` is the shape of the sheet, such as [1600, 900]. It is fitted in with room around it. A small card at the side: keep the shape of the picture and put the card into a corner. For a phone video make the sheet tall, such as [900, 1600].
- `fit` "cover" fills the picture to its edges, for confetti and grounds. `hold` "window" lays it on the recorded window, so that it moves with zooms: for arrows and rings.

The keys of `art`: `say` what it shows, its name on the timeline, `like`, `style`, `size`, `fit`, `hold`, `font`, `tones`, `data`, `parts`, `behind`, `come`, `go`, and `svg`: a whole SVG as text, which becomes parts with the ids it has.

`style` is a set of colours and letters: night, day, keynote, paper, newsroom, swiss, terminal, blueprint, broadcast, clay. Keep one style in the whole film. Its colours have names: ground, card, line, ink, quiet, rest, accent, second, third, fourth, good, bad. Use names, not codes. `tones` replaces or adds names: {"accent": "#2f6fe0"}. A colour may have an opacity: "accent/0.4".

`data` holds tables by name. A row is [name, value, value 2, ...], a name alone, or an object with name, value, more (a list), note, icon and tone.

To change a graphic, use the op `change` with its id. In `parts` an object changes parts by their id, null takes one away, a new id with a `kind` adds one, and "in" puts it into a group. read_edit with the id shows all of it.

After making one, look at it with see: once while it comes, once at rest. Look for words that touch or run out of their box and for things that do not line up. In a recording one for each 20 to 30 seconds is plenty.

Whole ones:

{"like": "bars", "say": "Time per task", "data": {"rows": [["Editing", 14], ["Recording", 9], ["Zooming", 6]]}, "parts": {"title": {"text": "Editing takes the most time"}, "sub": {"text": "Minutes for one video"}, "source": null}}
{"like": "stat-row", "style": "day", "say": "The week in numbers", "data": {"facts": [["videos", 12], ["zooms", 90]]}, "parts": {"title": {"text": "One week"}}}
{"like": "name-card", "say": "Who speaks", "parts": {"name": {"text": "Ada Berg"}, "role": {"text": "Research"}, "icon": {"icon": "user"}}}
