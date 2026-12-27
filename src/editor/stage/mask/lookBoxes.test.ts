import { describe, expect, it } from "vitest";
import type { Rect4 } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../shared/made/recipes";
import { boxesOf, boxOp, pickedLook } from "./lookBoxes";

const A: Rect4 = [0.1, 0.1, 0.2, 0.2];
const B: Rect4 = [0.5, 0.5, 0.2, 0.2];

describe("the boxes of an effect on the picture", () => {
  it("are the one place, or all the parts", () => {
    expect(boxesOf(look("k", "circle", 0, 1000, { rect: A }))).toEqual([A]);
    expect(boxesOf(look("k", "layers", 0, 1000, { parts: [A, B] }))).toEqual([A, B]);
    expect(boxesOf(look("k", "circle", 0, 1000))).toEqual([]);
    expect(boxesOf(null)).toEqual([]);
  });

  it("are not shown for an effect that has no use for them", () => {
    expect(boxesOf(look("k", "tilt", 0, 1000, { rect: A }))).toEqual([]);
    const made = (key: string) => look("k", "made-window", 0, 1000, { rect: A, made: madeOf(readyOf(key)!) });
    expect([boxesOf(made("one-colour-left")), boxesOf(made("film-look"))]).toEqual([[A], []]);
  });

  it("change one part and keep the others", () => {
    const k = look("k", "layers", 0, 1000, { parts: [A, B] });
    expect(boxOp(k, 1, A)).toEqual({ op: "update_look", id: "k", parts: [A, A] });
    expect(boxOp(look("k", "circle", 0, 1000, { rect: A }), 0, B)).toEqual({
      op: "update_look",
      id: "k",
      rect: B,
    });
  });

  it("follow the piece that is showing", () => {
    const pieces = [
      look("k", "circle", 0, 1000),
      look("k", "circle", 7500, 8500),
      look("o", "tilt", 0, 9000),
    ];
    expect(pickedLook(pieces, "k", 8000)).toBe(pieces[1]);
    expect(pickedLook(pieces, "k", 5000)).toBe(pieces[0]);
    expect(pickedLook(pieces, null, 0)).toBeNull();
  });
});
