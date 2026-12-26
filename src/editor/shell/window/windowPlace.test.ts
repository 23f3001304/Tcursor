// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { inside, keepPlace, openingRect, readPlace, toggled, windowed, type Screen } from "./windowPlace";

const main: Screen = { x: 0, y: 0, w: 1920, h: 1032, scale: 1 };
const side: Screen = { x: -2560, y: 100, w: 2560, h: 1400, scale: 1.25 };
const both = [main, side];
const rect = (x: number, y: number, w: number, h: number) => ({ x, y, w, h });

beforeEach(() => localStorage.clear());

describe("where the editor opens", () => {
  it("fills the screen the first time, and leaves the taskbar free", () => {
    expect(openingRect(null, both, main)).toEqual(rect(0, 0, 1920, 1032));
  });

  it("comes back where it was, on the screen it was on", () => {
    const was = { ...rect(-2000, 200, 1500, 1000), full: false };
    expect(openingRect(was, both, main)).toEqual(rect(-2000, 200, 1500, 1000));
    expect(openingRect({ ...was, full: true }, both, main)).toEqual(rect(-2560, 100, 2560, 1400));
  });

  it("comes back onto a screen that is there when its own is gone", () => {
    const was = { ...rect(-2000, 200, 2400, 1300), full: false };
    expect(openingRect(was, [main], main)).toEqual(rect(0, 0, 1920, 1032));
  });

  it("is never smaller than it can work in, nor bigger than the screen", () => {
    expect(inside(rect(100, 100, 300, 200), main)).toEqual(rect(100, 100, 880, 560));
    expect(inside(rect(-3000, 0, 300, 200), side)).toEqual(rect(-2560, 100, 1100, 700));
  });
});

describe("the middle window button", () => {
  it("fills the screen the window is on, then goes back to the size before", () => {
    const small = rect(200, 100, 1200, 800);
    keepPlace(small, main);
    const big = toggled(small, readPlace(), main);
    expect(big).toEqual(rect(0, 0, 1920, 1032));
    keepPlace(big, main);
    expect(readPlace()).toEqual({ ...small, full: true });
    expect(toggled(big, readPlace(), main)).toEqual(small);
  });

  it("goes to a centred window when there is no size to go back to", () => {
    const small = toggled(main, null, main);
    expect(small).toEqual(windowed(main));
    expect(small.x).toBe(Math.round((1920 - small.w) / 2));
    expect(small.w).toBeLessThan(1920);
  });
});

it("ignores a stored place that makes no sense", () => {
  localStorage.setItem("tcursor.editor.window", '{"x":1,"y":null,"w":9,"h":9}');
  expect(readPlace()).toBeNull();
  localStorage.setItem("tcursor.editor.window", "nonsense");
  expect(readPlace()).toBeNull();
});
