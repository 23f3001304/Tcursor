# styles

Looks that make the picture out of something else. They are the seasoning: a film lives from its story, and one look, used twice, says more than eight used once. list_looks with a group reads its looks and sliders. All are taken with the op effect and `like`.

Choose by the reason:

- dither: young, technical, made by hand. dithered or few-colours for an opening, a title or a chapter; dots-around to point at one thing; dot-glow as a calm ground behind the window; dots-over as a cut; dark-dots over a photo.
- signs: code, data, AI at work. terminal, colour-signs, block-shades, number-field; for one to three seconds, while nothing has to be read.
- print: a brand with a history, a poster, a number that counts. riso, four-inks, screen-print, engraved, newsprint; stamped-ink for one word.
- signal: music, speed, irony. tape and tube-screen for "how it was before"; lamp-wall and screen-close for scale; sorted, lagging-blocks, crushed-video as an accent of half a second.
- drawn: an idea before it is a product. pencil, blueprint, ink-line, then the real picture; flat-colours, oil-paint for a photo.
- surface: calm things for a whole film. paper, grain, leaf-shade, window-shade and canvas at a low strength; crumpled and folded-poster for a poster.
- colour: silver, split-tone, cross-colour for a whole film; night-turn, negative, solar for a moment.
- time: only where something moves. trail, speed-smear, what-moved for the pointer and for scrolling; freeze-line to stop and explain; stutter and step-print on a beat.
- shine: halation low over everything, soft-mist for a gentle picture, gate-weave with grain.
- through: split-worlds for before and after, scan-over for "it is being checked", two-worlds and look-lens to show a second layer.
- flash: cuts for trailers and music. white-flash and exposure-pop are the usual ones; zoom-punch, whip-flash for energy; burst before a reveal; black-blink for weight; smash-colour with one word of the op text on it; film-burn, light-wipe when it should be warm.

What makes them good:

- One family per film, one or two looks from it, the same colours as the brand: give `made` {"tones": [...]}. Two tones for dots, print and signs; never a rainbow.
- Put the change on a cause: a cut, a beat, a word, a click. In within half a second, hold, out faster.
- Text in the recording stays readable or nobody has to read it. Dots, signs, drawing and stamps are for moments of one to four seconds; paper, grain, halation and colour may stay for the whole film at about half their strength.
- Order: first the lens (halation), then the material (grain, paper), then the screen (tape, tube-screen). Not more than two of them on top of each other, and never two kinds of dots.
- Dots and signs stand still on the pixels of the film. While the camera zooms, choose "The window" in hold, if there is that slider, so that they go with the page.
- Flash cuts: at most three in a row and only in a fast part. In a calm film none, or one. The engine never lets more than three flashes a second through, over all effects together, and makes red ones softer; it is no use to ask for more.

What looks cheap: a look over the whole film because it was there; broken signals without a joke or music; glitch on a business page; every cut another change; strong grain over a light interface; sepia.

Your own ones know more than the usual names of how_to effects:

- `knobs` with "names": ["All", "Only the dark"] are a choice: the value is 0 for the first.
- In `pixels`: `daub` the size of a brush that paints the picture, 0.01 is large; `clean` 1 draws hard patterns smoothly when they turn or move; `ago` how many seconds old the picture is, with `past` up to 3 beside `parts` as the furthest it looks back; `still` 1, 2, 3 other moments of the recording.
- `flash` beside `parts`: a formula from t, left, len, p, k, s, w and frame for how bright a flash is; every formula then knows it as `flash`, already made safe. Whatever gets bright or dark at once has to come from it.
- For dots on whole pixels: "c1 = max(round(size / one_px), 1) * one_px; gx = floor((x + w / 2) / c1); gy = floor((y + 0.5) / c1)".

{"like": "dithered", "name": "Brand dots", "tones": ["#1b2a5e", "#f3efe4"]}
{"name": "Dots in the dark", "on": "picture", "come": 0.4, "go": 0.4, "tones": ["#ff5b2e"], "knobs": [{"key": "much", "name": "How much", "from": 0, "to": 1, "at": 0.5}], "parts": [{"pixels": {"with": "c1 = max(round(0.003 / one_px), 1) * one_px; gx = floor((x + w / 2) / c1); gy = floor((y + 0.5) / c1); l1 = lum((gx + 0.5) * c1 - w / 2, (gy + 0.5) * c1 - 0.5, 0.01)", "paint": "step(1 - (1 - smoothstep(0, 0.5, l1)) * much * p, blue_noise(gx, gy))", "show": "1"}}]}
{"name": "Late colours", "on": "picture", "come": 0.2, "go": 0.2, "past": 0.6, "parts": [{"pixels": {"green": "past_green(x, y, 0.1)", "blue": "past_blue(x, y, 0.2)", "show": "p"}}]}
{"name": "Cut with light", "on": "cut", "tones": ["#ffffff"], "flash": "1 - out(k)", "parts": [{"pixels": {"next": "1", "gain": "1 + flash * 2", "paint": "clamp(flash * 1.4 - 0.4)"}}]}
