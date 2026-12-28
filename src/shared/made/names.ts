import { FUNCTIONS, type Said } from "../words/kinds/formula";

export interface NameGroup {
  name: string;
  names: readonly Said[];
}

const TIME: NameGroup = {
  name: "Time",
  names: [
    ["p", "how much of the effect is in, 0 to 1 and back"],
    ["k", "how far through the block, 0 to 1"],
    ["t", "seconds since it began"],
    ["left", "seconds until it ends"],
    ["len", "how long it lasts"],
    ["frame", "the number of the picture"],
    ["s", "its strength, 0 to 1"],
    ["flash", "how bright its own flash is now, 0 to 1"],
  ],
};
const MOUSE: NameGroup = {
  name: "Mouse",
  names: [
    ["px", "the pointer, across"],
    ["py", "the pointer, down"],
    ["vx", "its speed, across"],
    ["vy", "its speed, down"],
    ["cx", "the last click, across"],
    ["cy", "the last click, down"],
    ["ca", "seconds since that click"],
    ["lx", "the click before, across"],
    ["ly", "the click before, down"],
    ["la", "seconds since that one"],
    ["cn", "how many clicks there were"],
  ],
};
const PICTURE: NameGroup = {
  name: "Picture and window",
  names: [
    ["w", "how wide the picture is, its height is 1"],
    ["ww", "how wide the window is"],
    ["wh", "how high the window is"],
    ["wr", "how round its corners are"],
    ["zoom", "how close the camera is"],
    ["ax", "the middle of your box, across"],
    ["ay", "the middle of your box, down"],
    ["aw", "how wide your box is"],
    ["ah", "how high your box is"],
    ["em", "how high a letter of the words is"],
    ["win_x", "the middle of the window, across"],
    ["win_y", "the middle of the window, down"],
    ["text_light", "how bright the text is set, 1 as usual"],
    ["one_px", "how large a pixel of the film is"],
  ],
};
const SEEN: NameGroup = {
  name: "What is seen there",
  names: [
    ["red", "its red, 0 to 1"],
    ["green", "its green, 0 to 1"],
    ["blue", "its blue, 0 to 1"],
    ["bright", "how bright it is, 0 to 1"],
    ["ink", "how much of the words is there, 0 to 1"],
  ],
};
const POINT: NameGroup = {
  name: "The point",
  names: [
    ["x", "from the middle, across"],
    ["y", "from the middle, down"],
    ["u", "across the picture, 0 to 1"],
    ["v", "down the picture, 0 to 1"],
    ["wx", "across the window, 0 to 1"],
    ["wy", "down the window, 0 to 1"],
    ["edge", "how far from the edge of the window"],
    ["near", "how far from the edge of your box"],
  ],
};
// Only for an effect that has a word.
export const WORD_NAMES: NameGroup = {
  name: "The word",
  names: [
    ["word_n", "how many letters it has"],
    ["hole_x", "the middle of its largest hole, across"],
    ["hole_y", "the middle of that hole, down"],
    ["hole_w", "half as wide as that hole"],
    ["hole_h", "half as high as that hole"],
    ["stem_x", "where its strokes are widest, across"],
    ["stem_y", "where they are widest, down"],
    ["stem_r", "how much room there is, from that middle"],
  ],
};
const CORNER: NameGroup = {
  name: "The sheet",
  names: [
    ["i", "which sheet it is, from 0"],
    ["n", "how many there are"],
    ["r", "a chance number of its own"],
    ["u", "across the sheet, 0 to 1"],
    ["v", "down the sheet, 0 to 1"],
    ["fx", "where it is when it lies flat, across"],
    ["fy", "where it is when it lies flat, down"],
  ],
};
const ON_SHEET: NameGroup = {
  name: "Only for its colours",
  names: [
    ["x", "where the point is, across"],
    ["y", "where the point is, down"],
    ["z", "where the point is, towards you"],
    ["face", "1 on its front, -1 on its back"],
    ["win_edge", "how far from the edge of the window"],
  ],
};

export const PIXEL_NAMES: readonly NameGroup[] = [POINT, TIME, MOUSE, PICTURE, SEEN];
export const SHEET_NAMES: readonly NameGroup[] = [CORNER, ON_SHEET, TIME, MOUSE, PICTURE, SEEN];

export const MADE_FUNCTIONS: readonly string[] = [
  ...FUNCTIONS,
  "out(a)",
  "into(a)",
  "snap(a)",
  "rot_x(x, y, turn)",
  "rot_y(x, y, turn)",
  "box(x, y, w, h, corner)",
  "seg(x, y, ax, ay, bx, by)",
  "fill(edge, soft)",
  "dither(x, y)",
  "cells(x, y)",
  "cell(x, y)",
  "glyph(full, u, v)",
  "one_of(i, a, b, c)",
  "shuffled(i, n)",
  "char_at(number, u, v)",
];
// What a picture shows at another place, softened when a third value is given.
export const LOOKING: readonly string[] = [
  "red(x, y)",
  "green(x, y)",
  "blue(x, y)",
  "lum(x, y)",
  "word(x, y)",
  "next(x, y)",
  "ink_edge(x, y, far)",
  "ink_soft(x, y, wide)",
  "ink_most(x, y, ax, ay)",
  "ink_mean(x, y, ax, ay)",
  "letter_at(i, u, v)",
  "word_hole(x, y)",
  "blue_noise(x, y)",
  "nearest_tone(red, green, blue, level)",
  "tone_red(number)",
  "tone_green(number)",
  "tone_blue(number)",
  "edge_way(x, y, wide)",
  "edge_much(x, y, wide)",
  "sort_run(x, y, dx, dy, low, high)",
  "past_red(x, y, ago)",
  "past_green(x, y, ago)",
  "past_blue(x, y, ago)",
  "past_lum(x, y, ago)",
  "was_red(x, y)",
  "was_green(x, y)",
  "was_blue(x, y)",
  "was_lum(x, y)",
];
