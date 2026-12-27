import { describe, expect, it } from "vitest";
import type { OwnEffect } from "../../../../hud/settings/settings";
import { look } from "../../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../../shared/made/recipes";
import { addOwn, removeOwn, renameOwn } from "./ownEffects";

const dive = { ...madeOf(readyOf("dive")!), name: "Dive" };
const block = look("k", "made-cut", 1000, 2200, { made: dive, set: { far: 3 } });
const none: { own_effects?: OwnEffect[] } = {};

describe("the effects somebody kept", () => {
  it("hold everything, with the sliders where they stand, the length and the new name", () => {
    const [one] = addOwn(none, " Big dive ", block).own_effects!;
    expect(one).toMatchObject({ id: "oe1", name: "Big dive", secs: 1.2 });
    expect(one.made).toMatchObject({ name: "Big dive", like: "dive", parts: dive.parts });
    expect(one.made.knobs![0]).toMatchObject({ key: "far", at: 3 });
  });

  it("each have a name and an id of their own", () => {
    const two = addOwn(addOwn(none, "A", block), "B", block);
    expect(two.own_effects!.map((o) => o.id)).toEqual(["oe1", "oe2"]);
    expect(addOwn(two, "a", block)).toBe(two);
    expect(addOwn(two, "C", look("t", "tilt", 0, 100))).toBe(two);
    const again = addOwn(removeOwn(two, "oe1"), "C", block);
    expect(again.own_effects!.map((o) => [o.id, o.name])).toEqual([
      ["oe2", "B"],
      ["oe1", "C"],
    ]);
  });

  it("can be renamed, but not to a name that is taken", () => {
    const two = addOwn(addOwn(none, "A", block), "B", block);
    const [, b] = renameOwn(two, "oe2", "Beta").own_effects!;
    expect([b.name, b.made.name]).toEqual(["Beta", "Beta"]);
    expect(renameOwn(two, "oe2", "A")).toBe(two);
  });
});
