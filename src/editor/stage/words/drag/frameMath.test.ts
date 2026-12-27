import { describe, expect, it } from "vitest";
import type { Words } from "../../../../shared/words/types";
import { whole } from "../../../../shared/words/words";
import {
  grown,
  halfPx,
  inFrame,
  middleOf,
  movedAt,
  roundTurn,
  sizedBy,
  turnedTo,
  type Ground,
  type Room,
} from "./frameMath";

const page: Ground = { at: [0, 0], size: [1600, 900] };
const room: Room = { half: [0.2, 0.06], size: 0.1 };
const text = (w: Partial<Words> = {}) => whole({ text: "Hello there", face: { size: 0.1 }, ...w });
const tol: [number, number] = [8 / 1600, 8 / 900];

describe("moving a text", () => {
  const half: [number, number] = [320, 54];

  it("catches the middle of the picture, and shows the line it caught", () => {
    const got = movedAt([0.4, 0.3], [156, 183], half, page, tol);
    expect(got).toEqual({ at: [0.5, 0.5], guideX: 0.5, guideY: 0.5 });
  });

  it("catches the margin with an edge of the text", () => {
    const { at, guideX } = movedAt([0.5, 0.5], [-400 - 3, 0], half, page, tol);
    expect(guideX).toBeCloseTo(0.045);
    expect(at[0] - 0.2).toBeCloseTo(0.045, 3);
  });

  it("goes anywhere without the lines", () => {
    const { at, guideX } = movedAt([0.4, 0.3], [156, 0], half, page, null);
    expect([at[0], guideX]).toEqual([0.4975, null]);
  });

  it("stands on the window when it lies on the window", () => {
    const win: Ground = { at: [100, 50], size: [800, 450] };
    expect(middleOf(win, [0.5, 0.5])).toEqual([500, 275]);
    expect(movedAt([0.5, 0.5], [80, 0], [10, 10], win, null).at).toEqual([0.6, 0.5]);
  });
});

describe("pulling a corner", () => {
  it("grows with the distance from the middle", () => {
    expect(grown([100, 100], [200, 100], [300, 100])).toBe(2);
  });

  it("changes only the size while there is room", () => {
    expect(sizedBy(text(), 1.5, { ...room, half: [0.2, 0.055] }, page)).toEqual({ face: { size: 0.15 } });
  });

  it("asks for more width before a line would break", () => {
    const change = sizedBy(text(), 3, { ...room, half: [0.2, 0.055] }, page);
    expect(change.face).toEqual({ size: 0.3 });
    expect(change.spot?.wide).toBeCloseTo(1.224);
  });

  it("keeps the breaks of a text that already runs on", () => {
    const change = sizedBy(text(), 0.5, { half: [0.4, 0.17], size: 0.1 }, page);
    expect(change).toEqual({ face: { size: 0.05 }, spot: { wide: 0.43 } });
  });

  it("knows that letters are larger on a window", () => {
    const one = text({ spot: { hold: "window" } });
    const high = { half: [0.2, 0.07], size: 0.1 } as Room;
    expect(sizedBy(one, 0.5, high, page)).toEqual({ face: { size: 0.05 } });
    expect(sizedBy(text(), 0.5, { ...high, half: [0.2, 0.09] }, page).spot).toBeDefined();
  });

  it("changes the width of a text that fills its width", () => {
    expect(sizedBy(text({ face: { fill: true } }), 0.5, room, page)).toEqual({ spot: { wide: 0.43 } });
  });

  it("lets the frame grow along before the engine has measured again", () => {
    expect(halfPx(page, room, 0.2)).toEqual([640, 108]);
  });
});

describe("turning", () => {
  it("follows the pointer around the middle", () => {
    expect(turnedTo(0, [0, 0], [0, -10], [5, -8.66], false)).toBe(30);
    expect(turnedTo(170, [0, 0], [0, -10], [5, -8.66], false)).toBe(-160);
  });

  it("catches straight and slanted by half, unless it is let free", () => {
    const near: [number, number] = [0.4, -10];
    expect(turnedTo(0, [0, 0], [0, -10], near, false)).toBe(0);
    expect(turnedTo(0, [0, 0], [0, -10], near, true)).toBe(2);
  });

  it("knows the straight box around it", () => {
    const [w, h] = roundTurn([100, 20], 90);
    expect([Math.round(w), Math.round(h)]).toEqual([20, 100]);
  });
});

it("is pressed inside its turned frame only", () => {
  expect(inFrame([100, 40], [100, 100], [20, 80], 0, 0)).toBe(true);
  expect(inFrame([100, 40], [100, 100], [20, 80], 90, 0)).toBe(false);
  expect(inFrame([160, 100], [100, 100], [20, 80], 90, 0)).toBe(true);
});
