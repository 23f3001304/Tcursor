import { describe, expect, it } from "vitest";
import { lengthOf, notCutYet, quietAround } from "./quiet";

describe("quietAround", () => {
  it("keeps a silent stretch with nothing in it whole", () => {
    expect(quietAround([[2000, 7000]], [500, 9000])).toEqual([{ s: 2000, e: 7000 }]);
  });
  it("never cuts a click out, even a silent one", () => {
    expect(quietAround([[1000, 10_000]], [5000])).toEqual([
      { s: 1000, e: 4500 },
      { s: 5500, e: 10_000 },
    ]);
  });
  it("drops the scraps left between clicks", () => {
    expect(quietAround([[0, 4000]], [1000, 2500])).toEqual([{ s: 3000, e: 4000 }]);
  });
});

it("offers only what has not been cut yet", () => {
  const quiet = [
    { s: 0, e: 1000 },
    { s: 5000, e: 8000 },
  ];
  expect(notCutYet(quiet, [{ start_ms: 200, end_ms: 900 }])).toEqual([quiet[1]]);
  expect(lengthOf(quiet)).toBe(4000);
});
