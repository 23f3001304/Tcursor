import { describe, expect, it } from "vitest";
import { heldGraphic, type GraphicBox } from "./heldGraphic";

const box = (over: Partial<GraphicBox> = {}): GraphicBox => ({
  id: "g",
  layer: 0,
  stand: undefined,
  ground: { at: [0, 0], size: [1000, 500] },
  area: [0.5, 0.4, 0.9, 0.6],
  page: [1000, 500],
  ...over,
});
const near = (pt: readonly number[], to: readonly number[]) =>
  pt.forEach((v, i) => expect(v).toBeCloseTo(to[i], 0));

describe("heldGraphic", () => {
  it("lies where the parts are when nothing was moved", () => {
    const held = heldGraphic(box());
    near(held.middle, [700, 250]);
    near(held.half, [200, 50]);
  });

  it("follows the place, the size and the turn around the middle of the picture", () => {
    const held = heldGraphic(box({ stand: { at: [0.1, 0], size: 0.5, turn: 90 } }));
    near(held.middle, [600, 350]);
    near(held.half, [100, 25]);
    expect(held.turn).toBe(90);
  });

  it("measures its parts on the window when it lies on that", () => {
    const held = heldGraphic(box({ ground: { at: [100, 50], size: [500, 250] } }));
    near(held.middle, [450, 175]);
    near(held.half, [100, 25]);
  });

  it("keeps its middle when it is turned or sized", () => {
    const held = heldGraphic(box({ stand: { at: [-0.1, 0.2] } }));
    near(held.turned(30).pose.middle, held.middle);
    near(held.grown(1.7).pose.middle, held.middle);
  });

  it("does not grow or shrink past what the engine takes", () => {
    const held = heldGraphic(box());
    expect(held.grown(100).size).toBe(4);
    expect(held.grown(0.001).size).toBe(0.1);
  });

  it("snaps its middle to the middle of the picture", () => {
    const next = heldGraphic(box()).moved([-196, 0], [0.01, 0.01]);
    near(next.pose.middle, [500, 250]);
    expect(next.guideX).toBe(0.5);
  });
});
