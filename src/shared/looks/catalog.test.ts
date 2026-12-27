import { describe, expect, it } from "vitest";
import { entryOf, GROUPS, inGroup, LOOKS, lookName, MIXES, mixOf } from "./catalog";

const twice = (names: string[]) => names.filter((n, i) => names.indexOf(n) !== i);

describe("the catalogue of effects", () => {
  it("has every effect once, in a group that exists, and no empty group", () => {
    expect(LOOKS).toHaveLength(140);
    expect(twice(LOOKS.map((e) => e.key))).toEqual([]);
    expect(twice(LOOKS.map((e) => e.name))).toEqual([]);
    const sizes = GROUPS.map((g) => inGroup(g.key).length);
    expect(sizes.every((n) => n > 0)).toBe(true);
    expect(sizes.reduce((a, b) => a + b, 0)).toBe(LOOKS.length);
  });

  it("gives every effect a line that says what it does", () => {
    expect(LOOKS.filter((e) => !e.say.endsWith(".") || e.secs <= 0).map((e) => e.key)).toEqual([]);
  });

  it("only offers settings a control can show", () => {
    const bad = LOOKS.flatMap((e) =>
      e.set
        .filter((s) => {
          if (s.kind === "pick") return !s.choices?.some((c) => c.key === s.first);
          if (s.kind === "amount") return typeof s.first !== "number" || s.first < 0 || s.first > 1;
          return typeof s.first !== "string";
        })
        .map((s) => `${e.key}.${s.key}`),
    );
    expect(bad).toEqual([]);
  });

  it("hides a setting only behind another one of the same effect", () => {
    const bad = LOOKS.flatMap((e) =>
      e.set
        .filter(({ when }) => when && !e.set.some((s) => s.key === when.key))
        .map((s) => `${e.key}.${s.key}`),
    );
    expect(bad).toEqual([]);
  });

  it("makes mixes of effects that exist, each at a place of its own", () => {
    expect(MIXES).toHaveLength(18);
    for (const m of MIXES) {
      const places = m.parts.map((q) => entryOf(q.look)?.place ?? "missing");
      expect([m.key, places.includes("missing" as never), twice(places)]).toEqual([m.key, false, []]);
    }
    expect(mixOf("golden")?.parts.map((q) => q.look)).toEqual(["tilt", "sunlight"]);
  });

  it("has a name to show even for an effect it does not know", () => {
    expect([lookName("tilt"), lookName("from-the-future")]).toEqual(["Tilt", "Effect"]);
  });
});
