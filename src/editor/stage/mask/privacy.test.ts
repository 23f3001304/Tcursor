import { describe, it, expect } from "vitest";
import type { EffectKind, EffectRegion } from "../../../shared/edit";
import { privacyAt, privacyPx, privacyStrength } from "./privacy";

function region(kind: EffectKind, rect?: [number, number, number, number]): EffectRegion {
  return {
    id: "p0",
    kind,
    start_ms: 1000,
    end_ms: 3000,
    fade_in_ms: 200,
    fade_out_ms: 400,
    layer: 0,
    rect,
  };
}

describe("privacyStrength mirrors strength_at", () => {
  it("is full for the whole region and ramps only outside it", () => {
    const e = region("blur", [0.1, 0.1, 0.2, 0.2]);
    const rows: [number, number][] = [
      [0, 0],
      [799, 0],
      [800, 0],
      [900, 0.5],
      [1000, 1],
      [2000, 1],
      [2999, 1],
      [3000, 1],
      [3200, 0.5],
      [3400, 0],
      [9000, 0],
    ];
    for (const [t, want] of rows) expect(privacyStrength(e, t), `t ${t}`).toBeCloseTo(want, 4);
  });

  it("cuts hard at the region bounds when the fades are zero", () => {
    const e = { ...region("pixelate", [0.1, 0.1, 0.2, 0.2]), fade_in_ms: 0, fade_out_ms: 0 };
    expect([999, 1000, 2999, 3000].map((t) => privacyStrength(e, t))).toEqual([0, 1, 1, 0]);
  });
});

describe("privacyAt", () => {
  it("keeps blur and pixelate with a rect, in layer order", () => {
    const blur = { ...region("blur", [0.1, 0.2, 0.3, 0.4]), layer: 1 };
    const pix = { ...region("pixelate", [0.5, 0.5, 0.25, 0.25]), id: "p1" };
    const got = privacyAt(
      [
        blur,
        pix,
        region("spotlight", [0.1, 0.1, 0.2, 0.2]),
        region("highlight", [0.1, 0.1, 0.2, 0.2]),
        region("blur"),
      ],
      2000,
    );
    expect(got.map((m) => m.pixelate)).toEqual([true, false]);
    expect(got[1].rect[0]).toBeCloseTo(0.1, 6);
    expect(got[1].rect[3]).toBeCloseTo(0.6, 6);
  });

  it("clamps a rect hanging off the frame and drops a mask outside its ramp", () => {
    const [m] = privacyAt([region("blur", [0.9, 0.9, 0.3, 0.3])], 2000);
    expect(m.rect[2]).toBe(1);
    expect(m.rect[3]).toBe(1);
    expect(privacyAt([region("blur", [0.1, 0.1, 0.2, 0.2])], 700)).toEqual([]);
  });
});

describe("privacyAt strength", () => {
  it("clamps a hand-edited strength to the ops range, as the export does", () => {
    const at = (strength: number) =>
      privacyAt([{ ...region("blur", [0.1, 0.1, 0.2, 0.2]), strength }], 2000)[0];
    expect(at(1e16).strength).toBe(0.12);
    expect(at(-3).strength).toBe(0.002);
  });
});

describe("privacyPx on a 1280x720 proxy", () => {
  it("sizes a default blur from the recording's height", () => {
    const [m] = privacyAt([region("blur", [0.1, 0.2, 0.3, 0.4])], 2000);
    const px = privacyPx(m, 1280, 720)!;
    expect(px.mn).toEqual([128, 144]);
    expect(px.mx[0]).toBeCloseTo(512, 4);
    expect(px.mx[1]).toBeCloseTo(432, 4);
    expect(px.r).toBeCloseTo(17.28, 4);
    expect(px.featherPx).toBeCloseTo(7.2, 4);
    expect(px.sigma).toBeCloseTo(Math.sqrt(210), 4);
  });

  it("halves the blur radius half way up the ramp", () => {
    const [m] = privacyAt([region("blur", [0.1, 0.2, 0.3, 0.4])], 900);
    expect(privacyPx(m, 1280, 720)!.sigma).toBeCloseTo(Math.sqrt(56), 4);
  });

  it("pushes an edge on the frame border past it", () => {
    const [m] = privacyAt([region("blur", [0, 0, 0.2, 0.2])], 2000);
    const px = privacyPx(m, 1280, 720)!;
    expect(px.r).toBeCloseTo(8.64, 4);
    const past = px.r + px.featherPx;
    expect(px.mn[0]).toBeLessThanOrEqual(-past);
    expect(px.mn[1]).toBeLessThanOrEqual(-past);
    expect(px.mx[0]).toBeCloseTo(256, 4);
    expect(px.mx[1]).toBeCloseTo(144, 4);
  });

  it("grows pixel cells from one pixel to the full size", () => {
    const pix = region("pixelate", [0.5, 0.5, 0.25, 0.25]);
    expect(privacyPx(privacyAt([pix], 2000)[0], 1280, 720)!.cell).toBeCloseTo(12.96, 4);
    expect(privacyPx(privacyAt([pix], 900)[0], 1280, 720)!.cell).toBeCloseTo(6.98, 4);
  });
});
