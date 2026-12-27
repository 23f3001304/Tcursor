import { describe, it, expect } from "vitest";
import { exactKey, wantsExact, SETTLE_MS, type ExactFrame } from "./useExactFrame";

const held = (key: string): ExactFrame => ({ key, img: {} as HTMLImageElement });

describe("exactKey", () => {
  it("files a frame under its number in the export and its edit generation", () => {
    expect(exactKey(1234.6, 3)).toBe("74|3");
    expect(exactKey(-5, 1)).toBe("0|1");
  });

  it("changes with either the instant or the doc, so a stale frame never matches", () => {
    expect(exactKey(1000, 1)).not.toBe(exactKey(1017, 1));
    expect(exactKey(1000, 1)).not.toBe(exactKey(1000, 2));
  });

  it("is the same all through one picture of the export", () => {
    expect(exactKey(1001, 1)).toBe(exactKey(1016, 1));
  });

  it("keys the held frame on the output instant it was fetched for", () => {
    expect(exactKey(4900, 7)).toBe("294|7");
    expect(exactKey(4900, 7)).not.toBe(exactKey(5000, 7));
    expect(wantsExact(false, false, "f", "294|7", held("300|7"))).toBe(true);
  });
});

describe("wantsExact", () => {
  it("asks only when paused, with a folder, with no draft, and not already held", () => {
    expect(wantsExact(false, false, "C:/rec", "10|1", null)).toBe(true);
    expect(wantsExact(true, false, "C:/rec", "10|1", null)).toBe(false);
    expect(wantsExact(false, true, "C:/rec", "10|1", null)).toBe(false);
    expect(wantsExact(false, false, "", "10|1", null)).toBe(false);
    expect(wantsExact(false, false, "C:/rec", "10|1", held("10|1"))).toBe(false);
    expect(wantsExact(false, false, "C:/rec", "10|2", held("10|1"))).toBe(true);
  });

  it("settles for longer than a frame and shorter than a beat", () => {
    expect(SETTLE_MS).toBeGreaterThan(16);
    expect(SETTLE_MS).toBeLessThan(400);
  });
});
