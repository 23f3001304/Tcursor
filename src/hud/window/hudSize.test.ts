import { describe, it, expect } from "vitest";
import { CARD, CARD_H, PILL_H, SHEET_H, SHEET_LIST_H, SIZE_VARS, hudSize, meterSize } from "./hudSize";

describe("hudSize", () => {
  it("is the card's own size while idle, whatever the take would show", () => {
    expect(hudSize("idle")).toEqual({ width: 380, height: CARD_H });
    expect(hudSize("idle", "list")).toEqual(hudSize("idle"));
  });

  it("adds up the card from the parts the styles use", () => {
    expect(CARD_H).toBe(548);
    expect(SIZE_VARS).toMatchObject({ "--h-h": `${CARD_H}px`, "--h-w": `${CARD.w}px`, "--h-row": "52px" });
  });

  it("the preview is 16:9 between the card's edges", () => {
    expect((CARD.w - CARD.pad * 2) / CARD.hero).toBeCloseTo(16 / 9, 1);
  });

  it("is one short pill during a take, exactly as wide as the card", () => {
    expect(hudSize("take")).toEqual({ width: CARD.w, height: PILL_H });
    expect(PILL_H).toBeLessThan(CARD_H / 4);
  });

  it("the sources sheet adds its own height and never changes the width", () => {
    expect(hudSize("take", "rows")).toEqual({ width: CARD.w, height: PILL_H + SHEET_H });
    expect(hudSize("take", "list")).toEqual({ width: CARD.w, height: PILL_H + SHEET_LIST_H });
    expect(SHEET_H).toBe(CARD.row * 3 + 8);
  });

  it("the sound wave takes the room the other parts leave, and always has some", () => {
    const wide = meterSize({ cam: false, warn: false }).w;
    expect(meterSize({ cam: true, warn: false }).w).toBe(wide - 54);
    expect(meterSize({ cam: false, warn: true }).w).toBe(wide - 30);
    expect(meterSize({ cam: true, warn: true }).w).toBeGreaterThanOrEqual(40);
  });
});
