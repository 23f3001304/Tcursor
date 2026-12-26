import { describe, it, expect } from "vitest";
import {
  CARD,
  CARD_H,
  FULL_PILL,
  PILL_H,
  SHEET_H,
  SHEET_LIST_H,
  SIZE_VARS,
  hudSize,
  takeWidth,
} from "./hudSize";

describe("hudSize", () => {
  it("is the card's own size while idle, whatever the take would show", () => {
    expect(hudSize("idle")).toEqual({ width: 380, height: CARD_H });
    expect(hudSize("idle", { cam: false, meter: false, warn: true }, "list")).toEqual(hudSize("idle"));
  });

  it("adds up the card from the parts the styles use", () => {
    expect(CARD_H).toBe(548);
    expect(SIZE_VARS).toMatchObject({ "--h-h": `${CARD_H}px`, "--h-w": `${CARD.w}px`, "--h-row": "52px" });
  });

  it("the preview is 16:9 between the card's edges", () => {
    expect((CARD.w - CARD.pad * 2) / CARD.hero).toBeCloseTo(16 / 9, 1);
  });

  it("is one short pill during a take", () => {
    expect(hudSize("take")).toEqual({ width: 473, height: PILL_H });
    expect(PILL_H).toBeLessThan(CARD_H / 4);
  });

  it("the pill has no room for a source that is off", () => {
    const full = takeWidth(FULL_PILL);
    expect(takeWidth({ ...FULL_PILL, cam: false })).toBe(full - 54);
    expect(takeWidth({ ...FULL_PILL, meter: false })).toBe(full - 164);
    expect(takeWidth({ ...FULL_PILL, warn: true })).toBe(full + 30);
  });

  it("the sources sheet adds its own height and never changes the width", () => {
    expect(hudSize("take", FULL_PILL, "rows")).toEqual({ width: 473, height: PILL_H + SHEET_H });
    expect(hudSize("take", FULL_PILL, "list")).toEqual({ width: 473, height: PILL_H + SHEET_LIST_H });
    expect(SHEET_H).toBe(CARD.row * 3 + 8);
  });
});
