# effects

The op `effect` lays an effect of your own on the video. Begin with a ready-made one where it is near what you want: list_looks with changes, grids, blocks, letters, stage, glass or space says what there is, with the sliders of each; how_to styles tells about dots, signs, print, screens, drawing, materials, colour, time, light and flash cuts. `like` takes it, `set` moves its sliders, `made` changes anything about it. Or write a new one in `made`. An effect for letters goes into the op `text`, as its `made`.

What makes an effect good: it has a cause that can be seen (a click, a cut, the pointer, a new page), the part that moves fast takes less than half a second, then everything holds still. One strong idea, few colours, no decoration. Nothing that has to be read may be bent, and nothing may flash more than three times in a second.

`made`:

- `name`, `say`: how the user finds it again. `on`: picture (the finished picture), window (the recording, wherever it stands), cut (from one clip to the next), space (the window leaves its place and stands in space).
- `knobs`: up to 8 sliders for the user: {key, name, from, to, at}. Formulas know the value by its key. Give two to four, with plain names, for what somebody will want to change.
- `tones`: up to 6 colours. `ground`: 0 to 1, how much of the flat colour there is that `under` tone lays behind sheets. `come`, `go`: seconds in which `p` rises from 0 to 1 and falls again; `ease` snap, out, smooth, even for that. `fps` 12 draws it in steps, as if by hand; 0 is smooth.
- `word`: {text, font, weight}, one word as large as the picture whose letters are shapes for `pixels`: word(x, y) is 1 in them. `ax`, `ay`, `aw`, `ah` are then its box, `word_n` counts its letters, `hole_x`, `hole_y`, `hole_w`, `hole_h` are middle and half size of its largest hole, `stem_x`, `stem_y`, `stem_r` the widest place in its strokes.
- `parts`: up to 6, one after the other, each on what the last one left. Each is {"pixels": {...}} or {"sheets": {...}}.

Every formula knows, in picture heights from the middle, y down: `t`, `left`, `len` seconds, `p` how much of it is there, `k` 0 to 1 over the whole block, `s` its strength, `w` how wide the picture is; `px`, `py` the pointer and `vx`, `vy` its speed; `cx`, `cy` the last click, `ca` seconds since it, 100 when there was none; `lx`, `ly`, `la` the click before; `cn` how many; `ax`, `ay`, `aw`, `ah` middle and size of the box you gave, else of the window; `ww`, `wh` size of the window, `wr` its corner; `zoom`, `frame`; `em` how large the letters of a text are set; `win_x`, `win_y` the middle of the window; `text_light` how bright the text is set; `one_px` the size of a pixel.

`pixels` works on every point:
- It also knows `x`, `y` the point, `u`, `v` 0 to 1 across the picture, `wx`, `wy` 0 to 1 across the window, `edge` how far outside the window and `near` how far outside the box it is, negative inside. Colours also know `red`, `green`, `blue`, `bright` and `ink`, what is seen there after moving.
- `with`: steps that all of them may use, up to 40. `x`, `y`: where the picture for this point is taken from; "x / 1.1" makes it larger. `beyond` what lies outside: stretch, mirror, repeat, nothing.
- `smear_x`, `smear_y` a streak that long; `split_x`, `split_y` red and blue apart; `blur` how soft, 0.01 is much; `high` a surface like glass whose slopes bend the picture by `bend` (0.0005 to 0.003) and shine by `shine`.
- `red`, `green`, `blue` the colour itself, `gain` times, `lift` plus; `paint` covers with a tone, `glow` adds light of it, `tone` 0 to 1 which one; `show` how much of all this is seen. Without `show` it follows `p`.
- On a cut: `next` 0 to 1 how much of the next clip is there, `x2`, `y2` where that is taken from. Without `next` it changes hard in the middle.

`sheets` are up to 400 sheets in space:
- `of` window, picture, next, stills, tones, words. `many`; `cells` [across, down], many for bending, [1, 1] for flat ones; `wide`, `high` their size; `under` what is behind them: picture, next, tone.
- `x`, `y`, `z` where a corner is, z away from the viewer. They know `u`, `v` along the sheet, `i` of `n` which one, `r` its chance, `win_edge` how far outside the window it is, `fx`, `fy` where it would lie flat. `pu`, `pv` which part of the picture lies there, `wrap` true to begin again.
- The camera: `turn_x`, `turn_y`, `turn_z` in degrees, `move_x`, `move_y`, `move_z`, `grow`; `eye` 40 is usual. `lit`, `gloss`, `shadow`, `blur`, `show` and the colours as above. `glass` true lets them be seen through each other.

At `p` 0 everything must look as if there were no effect, or it jumps when it begins. A cut needs 0.4 to 0.9 seconds and has to end on the clean next clip.

Whole examples of `made`:

{"like": "dive", "name": "Dive into the button"}
{"name": "Press", "say": "The window gives way for a moment under every click.", "on": "window", "come": 0, "go": 0, "knobs": [{"key": "deep", "name": "How deep", "from": 0, "to": 0.1, "at": 0.035}], "parts": [{"pixels": {"with": "e1 = exp(-ca * 7) * deep; d = length(x - cx, y - cy); f1 = exp(-d * d * 9)", "x": "x + (x - cx) * e1 * f1", "y": "y + (y - cy) * e1 * f1", "gain": "1 - e1 * f1 * 3", "show": "1"}}]}
{"name": "Only this", "say": "Everything but the box turns to one colour.", "on": "window", "come": 0.4, "go": 0.3, "ease": "snap", "tones": ["#e8432e"], "parts": [{"pixels": {"tone": "0", "paint": "smoothstep(0, 0.002, near) * 0.92", "red": "red", "show": "p"}}]}
{"name": "Blinds", "on": "cut", "knobs": [{"key": "many1", "name": "Strips", "from": 2, "to": 24, "at": 8}], "parts": [{"pixels": {"with": "s1 = floor(u * many1); e = snap(k * 1.6 - s1 / many1 * 0.6)", "next": "step(v, e)", "y2": "y + (1 - e) * 0.25"}}]}
{"name": "Cards from the side", "on": "space", "come": 0.9, "go": 0.6, "ease": "out", "knobs": [{"key": "angle", "name": "Turn", "from": 0, "to": 60, "at": 26}], "parts": [{"sheets": {"many": 4, "cells": [1, 1], "x": "fx + i * 0.16 * p", "y": "fy - i * 0.05 * p", "z": "i * 0.22 * p", "turn_y": "angle * p", "gain": "1 - i * 0.12 * p", "shadow": "0.6"}}]}
