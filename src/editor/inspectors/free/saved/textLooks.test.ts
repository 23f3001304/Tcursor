import { expect, it } from "vitest";
import type { TextLook } from "../../../../hud/settings/settings";
import { whole } from "../../../../shared/words/words";
import { nameError } from "../../../panels/layout/named";
import { addTextLook, hasLook, hasMotion, kept, removeTextLook, renameTextLook, saysOf } from "./textLooks";

const w = whole({
  text: "Hello",
  face: { size: 0.3, side: "left", weight: 900 },
  ink: { glow: 0.4 },
  spot: { at: [0.2, 0.2] },
  steps: [{ secs: 1 }],
  style: "poster-red",
});
const own = (id: string, name: string, words = kept(w, "both")): TextLook => ({ id, name, words });

it("keeps a look without the words, their place, their size and their side", () => {
  const look = kept(w, "look");
  expect(look).toMatchObject({ style: "poster-red", face: { weight: 900 }, ink: { glow: 0.4 } });
  expect(look).not.toHaveProperty("text");
  expect(look).not.toHaveProperty("spot");
  expect(look).not.toHaveProperty("steps");
  expect(look.face).not.toHaveProperty("size");
  expect(look.face).not.toHaveProperty("side");
});

it("keeps a motion with everything that moves, also what is empty", () => {
  const motion = kept(w, "motion");
  expect(motion).toMatchObject({ motion: null, steps: [{ secs: 1 }], waves: [], play: [], finish: [] });
  expect(motion).not.toHaveProperty("ink");
});

it("brings in the ready-made part before what was changed on it", () => {
  const keys = Object.keys(kept(w, "both"));
  expect(keys.indexOf("style")).toBeLessThan(keys.indexOf("ink"));
});

it("says what one holds", () => {
  const says = (["look", "motion", "both"] as const).map((k) => saysOf(own("a", "A", kept(w, k))));
  expect(says).toEqual(["Look", "Motion", "Look and motion"]);
  expect([hasLook(own("a", "A")), hasMotion(own("a", "A"))]).toEqual([true, true]);
});

it("adds, renames and removes in the app's settings", () => {
  let s = addTextLook({ theme: "dark" } as { theme: string; text_looks?: TextLook[] }, " Launch ", {});
  s = addTextLook(s, "Second", {});
  expect(s.text_looks?.map((t) => [t.id, t.name])).toEqual([
    ["tl1", "Launch"],
    ["tl2", "Second"],
  ]);
  s = renameTextLook(s, "tl2", "Third");
  s = removeTextLook(s, "tl1");
  expect(s.text_looks?.map((t) => t.name)).toEqual(["Third"]);
  expect(s.theme).toBe("dark");
});

it("wants a name that is not taken", () => {
  const list = [own("a", "Launch")];
  expect(nameError("", list)).toBe("Give it a name.");
  expect(nameError("launch", list)).toContain("already");
  expect(nameError("Launch", list, "a")).toBeNull();
});
