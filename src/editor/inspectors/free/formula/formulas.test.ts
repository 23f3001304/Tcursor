import { expect, it } from "vitest";
import { whole } from "../../../../shared/words/words";
import { LOOK_SLOTS, playSlots, WARP_SLOTS, whyNot } from "./formulas";

const w = whole({ text: "Hi", play: [{ y: "sin(t)" }, { x: "t" }], ink: { stuff: { tone: "u" } } });
const slot = (key: string) => [...LOOK_SLOTS, ...WARP_SLOTS].find((s) => s.key === key)!;

it("reads and writes one formula of the look", () => {
  expect(slot("tone").now(w)).toBe("u");
  expect(slot("tone").put(w, "v")).toEqual({ ink: { stuff: { tone: "v" } } });
  expect(slot("air-much").put(w, "near")).toEqual({ air: { much: "near" } });
});

it("takes an empty formula out again", () => {
  expect(slot("tone").put(w, "")).toEqual({ ink: { stuff: { tone: null } } });
  expect(slot("warp-x").put(w, "")).toEqual({ warp: { x: null } });
});

it("changes one set of a movement and keeps the others", () => {
  const change = playSlots(1)
    .find((s) => s.key === "play-y")!
    .put(w, "cos(t)");
  expect(change.play?.map((p) => [p.x, p.y])).toEqual([
    ["", "sin(t)"],
    ["t", "cos(t)"],
  ]);
});

it("begins a first set when there is none", () => {
  const bare = whole({ text: "Hi" });
  const change = playSlots(0)[0].put(bare, "t");
  expect(change.play).toHaveLength(1);
  expect(change.play?.[0]).toMatchObject({ y: "t", by: "letter" });
});

it("leaves out which field it was, and keeps the reason", () => {
  expect(whyNot('The formula for y makes no sense: there is no "foo" here')).toBe('There is no "foo" here.');
  expect(whyNot(new Error("Too many words"))).toBe("Too many words.");
});
