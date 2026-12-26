import { describe, expect, it } from "vitest";
import { clock, parseClock } from "./clock";

describe("clock", () => {
  it("pads seconds and carries a rounded minute", () => {
    expect(clock(0)).toBe("0:00.0");
    expect(clock(61234)).toBe("1:01.2");
    expect(clock(59960)).toBe("1:00.0");
    expect(clock(605000, 0)).toBe("10:05");
    expect(clock(1234, 2)).toBe("0:01.23");
    expect(clock(-50)).toBe("0:00.0");
  });
});

describe("parseClock", () => {
  it("reads minutes, bare seconds and a unit", () => {
    expect(parseClock("1:02.5")).toBe(62500);
    expect(parseClock(" 62.5 s ")).toBe(62500);
    expect(parseClock(".5")).toBe(500);
  });
  it("refuses anything that is not a time", () => {
    for (const bad of ["", "abc", "1:2:3", "-4", "1:"]) expect(parseClock(bad)).toBeNull();
  });
  it("reads back what clock prints", () => {
    for (const ms of [0, 900, 59900, 61200, 3600000]) expect(parseClock(clock(ms))).toBe(ms);
  });
});
