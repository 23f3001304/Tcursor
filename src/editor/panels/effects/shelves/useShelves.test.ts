import { expect, it } from "vitest";
import { inView } from "./useShelves";

const edges = [
  { key: "basics", top: -300 },
  { key: "studio", top: 40 },
  { key: "depth", top: 900 },
] as const;

it("names the last shelf that has reached the bar", () => {
  expect(inView(edges, 72, false)).toBe("studio");
  expect(inView(edges, 10, false)).toBe("basics");
  expect(inView(edges, 900, false)).toBe("depth");
});

it("names the last one at the very end, even when it is too short to reach the bar", () => {
  expect(inView(edges, 72, true)).toBe("depth");
});

it("names the first while there is nothing to look at", () => {
  expect(inView([], 72, true)).toBe("basics");
});
