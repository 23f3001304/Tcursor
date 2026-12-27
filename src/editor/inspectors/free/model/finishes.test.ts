import { expect, it } from "vitest";
import { whole } from "../../../../shared/words/words";
import { addFinish, dropFinish, finishesOf, kindsLeft, patchFinish } from "./finishes";
import { echoNote, inUse, surfaceNote } from "./notes";

const w = whole({
  text: "Hi",
  ink: { finish: [{ look: "glow", much: 0.4 }] },
  finish: [{ look: "glitch", when: "coming" }],
});

it("shows the finishes of the look and of the movement as one list", () => {
  expect(finishesOf(w).map((f) => f.finish.look)).toEqual(["glow", "glitch"]);
  expect(kindsLeft(w).some((k) => k.value === "glow" || k.value === "glitch")).toBe(false);
});

it("changes and removes a finish where it is kept", () => {
  const [glow, glitch] = finishesOf(w);
  expect(patchFinish(w, glow, { much: 0.9 })).toMatchObject({ ink: { finish: [{ much: 0.9 }] } });
  expect(patchFinish(w, glitch, { when: "ends" })).toMatchObject({ finish: [{ when: "ends" }] });
  expect(dropFinish(w, glitch)).toEqual({ finish: [] });
});

it("adds to the look, then to the movement, until both are full", () => {
  const four = Array.from({ length: 4 }, () => ({ look: "dots" as const }));
  expect(addFinish(w, "rays")?.ink?.finish).toHaveLength(2);
  expect(addFinish(whole({ text: "", ink: { finish: four } }), "rays")).toMatchObject({
    finish: [{ look: "rays" }],
  });
  expect(addFinish(whole({ text: "", ink: { finish: four }, finish: four }), "rays")).toBeNull();
});

it("says on a closed fold what is in use inside", () => {
  expect(surfaceNote(whole({ text: "", ink: { shine: 0.4, stuff: { metal: 1 } } }))).toBe("Shine, Metal");
  expect(echoNote(whole({ text: "", echo: { many: 1 }, trail: 0.4 }))).toBe("1 copy, Trail");
  expect(inUse(["a", "b", "c", false])).toBe("3 in use");
  expect(inUse([])).toBe("");
});
