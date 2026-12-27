// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import { motionValue } from "motion/react";
import { morph } from "./morph";

const seen = vi.hoisted(() => ({ calls: [] as string[], at: { x: 100, y: 100 }, glass: (): number => 0 }));
vi.mock("@tauri-apps/api/window", () => {
  class Size {
    constructor(
      public x: number,
      public y: number,
    ) {}
  }
  const win = {
    outerPosition: async () => seen.at,
    scaleFactor: async () => 1,
    setSize: async (s: Size) => void seen.calls.push(`size ${s.x} by ${s.y}, glass ${seen.glass()}`),
    setPosition: async (p: Size) => void seen.calls.push(`at ${p.x}, ${p.y}`),
  };
  const workArea = { position: { x: 0, y: 0 }, size: { width: 1920, height: 1040 } };
  return {
    getCurrentWindow: () => win,
    currentMonitor: async () => ({ workArea }),
    LogicalSize: Size,
    PhysicalPosition: Size,
  };
});
vi.mock("../../shared/ipc", () => ({ setCapturable: async () => true }));

const glassAt = (h: number) => {
  const glass = motionValue(h);
  seen.glass = () => glass.get();
  return glass;
};
beforeEach(() => {
  seen.calls = [];
  seen.at = { x: 100, y: 100 };
});

describe("morph", () => {
  it("cuts the window once, and only after the glass is out of the way", async () => {
    const glass = glassAt(548);
    await morph(glass, 62);
    expect(glass.get()).toBe(62);
    expect(seen.calls).toEqual(["size 380 by 62, glass 62"]);
  });

  it("makes room once, before the glass grows into it", async () => {
    const glass = glassAt(62);
    await morph(glass, 548);
    expect(glass.get()).toBe(548);
    expect(seen.calls).toEqual(["size 380 by 548, glass 62"]);
  });

  it("near the lower edge of the screen the window slides up while the glass grows", async () => {
    seen.at = { x: 100, y: 900 };
    await morph(glassAt(62), 548);
    expect(seen.calls[0]).toBe("size 380 by 548, glass 62");
    const ys = seen.calls.slice(1).map((c) => Number(c.split(", ")[1]));
    expect(ys[ys.length - 1]).toBe(1040 - 548);
    expect(ys).toEqual([...new Set(ys)].sort((a, b) => b - a));
    expect(seen.calls.slice(1).every((c) => c.startsWith("at 100,"))).toBe(true);
  });

  it("a second change takes over from where the glass is", async () => {
    const glass = glassAt(548);
    void morph(glass, 62);
    await new Promise((r) => setTimeout(r, 90));
    const between = glass.get();
    expect(between).toBeLessThan(548);
    await morph(glass, 548);
    expect(glass.get()).toBe(548);
    expect(seen.calls).toHaveLength(1);
    expect(seen.calls[0]).toMatch(/^size 380 by 548/);
  });
});
