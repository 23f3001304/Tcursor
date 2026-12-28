# src-tauri/src/edit/made/names.rs

The names a formula of a written effect may use. Lengths are in picture heights, so an effect looks the same at every size; y goes down; times are in seconds.

## EVERY

Known in every formula. `t` seconds since the effect began, `left` until it ends, `len` both. `k` goes 0 to 1 over the block; `p` goes 0 to 1 while the effect comes in and back while it leaves; `s` is its strength; `w` is how wide the picture is. `px`, `py` the pointer and `vx`, `vy` its speed. `cx`, `cy` the last click and `ca` the seconds since it (100 when there was none); `lx`, `ly`, `la` the same for the click before; `cn` how many clicks there were. `ax`, `ay`, `aw`, `ah` middle and size of the chosen box: the words' box on a text, else the whole window when none is chosen. `em` is the height of a letter's square, so an effect on words grows with them (without words a tenth of the picture). `ww`, `wh` window size, `wr` its corner radius, `zoom` the camera zoom, `frame` the picture number. `win_x`, `win_y` the middle of the window. `text_light` is how bright the text of the effect is set, 1 as usual. `one_px` is the size of one pixel of the picture, for patterns that have to lie on whole pixels.

## WORD

Known only to an effect with a word of its own: `word_n` letters, `hole_x`, `hole_y`, `hole_w`, `hole_h` the middle and half the size of the largest hole in it (or dot, or the widest place of its ink), `stem_x`, `stem_y`, `stem_r` the middle and the radius of the largest circle in its ink. `ax`, `ay`, `aw`, `ah` are then the box of the word. An effect without a word may use these names for its own steps.

## FLASH

Known only to an effect with a `flash` formula: how bright that flash is now, after the guard (`export/looks/made/time/flash.md`) has looked at it.

## FLASH_KNOWS

What the `flash` formula itself can count with: `t`, `left`, `len`, `p`, `k`, `s`, `w`, `frame` and the sliders. It is worked out ahead of time for the whole film, so it knows nothing about the pointer or the clicks.

## everywhere

```rust
pub fn everywhere(m: &Made) -> Vec<&'static str>
```

The names every formula of this effect knows: `EVERY`, `FLASH` when it flashes, and `WORD` when it has a word. The numbers in `values.rs` have the same order.

## POINT

For pixel parts: `x`, `y` from the middle, `u`, `v` 0 to 1 across the picture, `wx`, `wy` 0 to 1 across the window, `edge` and `near` the distance to the window and to the chosen box, negative inside.

## SEEN

What the picture shows at this point after it was moved and blurred (`red`, `green`, `blue`, `bright`), and `ink`, how much of the words is there. Only colour formulas know these.

## CORNER

For a sheet corner: `u`, `v` along the sheet, `i` of `n` sheets, `r` its own chance, `fx`, `fy` where it would lie flat in the middle.

## ON_SHEET

For a point on a finished sheet: `x`, `y`, `z`, `face`, 1 on the front and -1 on the back, and `win_edge`, how far from the edge of the window it is seen, negative inside.

## with

```rust
pub fn with<'a>(sets: &[&[&'a str]], more: &[&'a str]) -> Vec<&'a str>
```

The sets joined in order, then `more`. A formula refers to a name by its position in this list, so the order matters.
