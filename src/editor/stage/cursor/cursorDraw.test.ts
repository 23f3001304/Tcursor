import { describe, expect, it } from "vitest";
import type { ClickSample } from "../../../shared/ipc";
import { bounceScale, drawCursorSprite, type CursorPlace, type DrawCursor } from "./cursorPreview";
import { GLASS_ALPHA } from "./cursorGlass";
import { reach } from "./cursorTrail";

const picture = (name: string) => ({ name, complete: true, naturalWidth: 20, naturalHeight: 20 });
const img = (name: string) => picture(name) as unknown as HTMLImageElement;
const NAMES = ["arrow", "hand", "busy"];

interface Drawn {
  name: string;
  x: number;
  alpha: number;
  deg: number;
}

function record() {
  const [drawn, lenses]: [Drawn[], number[]] = [[], []];
  const canvas = { canvas: true };
  let now = { alpha: 1, deg: 0 };
  const kept: (typeof now)[] = [];
  const ctx = {
    canvas,
    set globalAlpha(a: number) {
      now.alpha = a;
    },
    save: () => kept.push({ ...now }),
    restore: () => (now = kept.pop() ?? now),
    rotate: (r: number) => (now.deg += (r * 180) / Math.PI),
    drawImage: (im: { name?: string }, x: number) =>
      im.name ? drawn.push({ name: im.name, x, alpha: now.alpha, deg: now.deg }) : lenses.push(1),
    ...Object.fromEntries(
      ["beginPath", "rect", "clip", "translate", "scale", "roundRect", "fill", "stroke"].map((k) => [
        k,
        () => undefined,
      ]),
    ),
  };
  return { ctx: ctx as unknown as CanvasRenderingContext2D, drawn, lenses };
}

const cursor = (over: Partial<DrawCursor> = {}): DrawCursor => ({
  style: "enhanced",
  size: 1,
  clickBounce: false,
  bounceIntensity: 1,
  motionBlur: 0,
  kinds: [],
  sprites: new Map(NAMES.map((n) => [n, img(n)])),
  hots: new Map(NAMES.map((n) => [n, [0, 0]])),
  canvasH: new Map(NAMES.map((n) => [n, 20])),
  captured: null,
  busy: null,
  busyFrames: [],
  material: null,
  tiltDeg: 0,
  back: "none",
  trail: [],
  ...over,
});

const place = (alpha = 1): CursorPlace => ({
  pos: [500, 0],
  panel: 1,
  clip: [0, 0, 1920, 1080],
  alpha,
  capturedScale: 1,
});

const draw = (c: DrawCursor, alpha = 1, clock: [number, number] = [1000, 1000]) => {
  const r = record();
  drawCursorSprite(r.ctx, place(alpha), clock, c, [], 1080);
  return r;
};

describe("drawCursorSprite", () => {
  it("fades with the screen, trail and recorded pointer included", () => {
    expect(draw(cursor(), 0.4).drawn.map((d) => d.alpha)).toEqual([0.4]);
    const trail = () => {
      const t: DrawCursor["trail"] = [];
      for (let ms = 900; ms < 1000; ms += 10) reach(t, ms, [ms - 500, 0]);
      return t;
    };
    const [full, half] = [1, 0.5].map((a) => draw(cursor({ motionBlur: 1, trail: trail() }), a).drawn);
    expect(full.length).toBeGreaterThan(10);
    half.forEach((d, i) => expect(d.alpha).toBeCloseTo(full[i].alpha / 2, 9));
    const captured = { track: [[0, 7]], images: new Map([[7, img("os")]]), hots: new Map(), srcW: 1 };
    const os = draw(cursor({ captured: captured as unknown as DrawCursor["captured"] }), 0.3).drawn;
    expect(os.map((d) => [d.name, d.alpha])).toEqual([["os", 0.3]]);
  });

  it("draws the trail on the output clock, oldest first, upright, under the leaning pointer", () => {
    const trail: DrawCursor["trail"] = [];
    reach(trail, 4950, [400, 0]);
    const { drawn } = draw(cursor({ motionBlur: 1, tiltDeg: 5, trail }), 1, [1000, 5000]);
    expect(trail.map((s) => s.ms)).toEqual([4950, 5000]);
    const xs = drawn.map((d) => d.x);
    expect(xs).toEqual([...xs].sort((a, b) => a - b));
    expect(drawn.slice(0, -1).every((d) => d.deg === 0 && d.alpha < 0.5)).toBe(true);
    expect(drawn[drawn.length - 1]).toEqual({ name: "arrow", x: 500, alpha: 1, deg: 5 });
  });

  it("drops the glass back below half, like the export's lens, and keeps the pointer", () => {
    expect(draw(cursor({ back: "glass" }), 0.5).lenses.length).toBe(1);
    const faint = draw(cursor({ back: "glass" }), 0.49);
    expect([faint.lenses.length, faint.drawn.length]).toEqual([0, 1]);
  });

  it("shows the pictures of a busy pack on the busy pointer only", () => {
    const pack = {
      busy: { anim: "spin", fps: 10, frames: 2 } as const,
      busyFrames: [img("busy_0"), img("busy_1")],
    };
    expect(draw(cursor(pack)).drawn[0].name).toBe("arrow");
    const busy = cursor({ ...pack, kinds: [{ t: 0, kind: "busy" }] });
    expect(draw(busy, 1, [1000, 1100]).drawn[0].name).toBe("busy_1");
  });

  it("hands one shape over to the next, and starts on the first one", () => {
    const kinds = [
      { t: 0, kind: "arrow" },
      { t: 1000, kind: "hand" },
    ];
    const at = (ms: number) => draw(cursor({ kinds }), 1, [ms, ms]).drawn;
    expect(at(1080).map((d) => d.name)).toEqual(["arrow", "hand"]);
    expect(at(1080).map((d) => d.alpha)).toEqual([expect.closeTo(0.125, 9), expect.closeTo(0.875, 9)]);
    expect(at(1160).map((d) => [d.name, d.alpha])).toEqual([["hand", 1]]);
    const first = draw(cursor({ kinds: [{ t: 0, kind: "hand" }] }), 1, [40, 40]).drawn;
    expect(first.map((d) => [d.name, d.alpha])).toEqual([["hand", 1]]);
  });

  it("plays the pictures of a waiting glass pointer without turning them", () => {
    const busy = { anim: "spin", fps: 10, frames: 2 } as const;
    const kinds = [{ t: 0, kind: "busy" }];
    const glass = { material: "glass", busy, busyFrames: [img("busy_0"), img("busy_1")], kinds };
    expect(draw(cursor(glass), 1, [1000, 1100]).drawn).toEqual([
      { name: "busy_1", x: 500, alpha: GLASS_ALPHA, deg: 0 },
    ]);
  });

  it("turns a glass pointer's spin in and out with the change of shape", () => {
    const glass = (kinds: DrawCursor["kinds"]) =>
      draw(cursor({ material: "glass", busy: { anim: "spin", fps: 24, frames: 0 }, kinds }), 1, [1080, 250])
        .drawn;
    const inward = glass([
      { t: 0, kind: "hand" },
      { t: 1000, kind: "busy" },
    ]);
    expect(inward.map((d) => d.name)).toEqual(["hand", "busy"]);
    expect(inward.map((d) => d.alpha / GLASS_ALPHA)).toEqual([
      expect.closeTo(0.125, 9),
      expect.closeTo(0.875, 9),
    ]);
    inward.forEach((d) => expect(d.deg).toBeCloseTo(90 * 0.875, 6));
    const outward = glass([
      { t: 0, kind: "busy" },
      { t: 1000, kind: "hand" },
    ]);
    outward.forEach((d) => expect(d.deg).toBeCloseTo(90 * 0.125, 6));
  });
});

it("dips on a click and never by more than the export does (Rust bounce_scale)", () => {
  const clicks = [{ t: 100, x: 0, y: 0 }] as ClickSample[];
  expect(bounceScale(clicks, 99, true, 1)).toBe(1);
  expect(bounceScale(clicks, 100, true, 1)).toBeCloseTo(0.64, 9);
  expect(bounceScale(clicks, 190, true, 1)).toBeCloseTo(0.82, 9);
  expect(bounceScale(clicks, 280, true, 1)).toBe(1);
  expect(bounceScale(clicks, 100, false, 1)).toBe(1);
  expect(bounceScale(clicks, 100, true, 3)).toBeCloseTo(0.64, 9);
});
