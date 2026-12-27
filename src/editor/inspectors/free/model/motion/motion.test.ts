import { describe, expect, it } from "vitest";
import { MOTIONS } from "../../../../../shared/words/recipes";
import type { Words } from "../../../../../shared/words/types";
import { STEP, whole } from "../../../../../shared/words/words";
import { sayPose, sayUnit, withPose } from "./pose";
import { addStep, addWave, dropStep, partsOf, patchStep, sayStep, sayTiming, sayWave } from "./steps";
import { strengthOf, withStrength } from "./strength";

const text = (w: Omit<Words, "text">) => whole({ text: "Hello", ...w });
const at = (list: { at: number }[]) => list.map((s) => s.at);

describe("the parts of a movement", () => {
  it("keeps what overlaps the entrance in the entrance, and the rest in the time it stays", () => {
    const w = text({
      from: { alpha: 0 },
      steps: [
        { at: 0, secs: 0.5, spread: 0.5 },
        { end: true, to: { alpha: 0 } },
        { at: 0.4, secs: 1, spread: 0 },
        { at: 2, to: { size: 1.2 } },
      ],
    });
    const parts = partsOf(w);
    expect([at(parts.come), at(parts.stay), at(parts.leave)]).toEqual([[0, 2], [3], [1]]);
  });

  it("goes on with the entrance as long as the text has not come to rest", () => {
    const w = text({
      from: { y: 2 },
      steps: [
        { at: 0, secs: 0.5, spread: 0, to: { y: 1 } },
        { at: 0.5, secs: 0.5, spread: 0 },
        { at: 1, to: { turn: 5 } },
      ],
    });
    expect(at(partsOf(w).come)).toEqual([0, 1]);
  });

  it("has no entrance when the text begins at rest", () => {
    const w = text({ steps: [{ at: 0, to: { size: 1.2 } }] });
    expect([at(partsOf(w).come), at(partsOf(w).stay)]).toEqual([[], [0]]);
  });
});

describe("what a card says", () => {
  it("tells the first step by what the text comes from, the others by where they go", () => {
    const w = text({
      from: { y: 1, alpha: 0 },
      steps: [
        { at: 0, secs: 0.6, spread: 0.3 },
        { at: 2, to: { size: 1.5 } },
        { at: 3, to: {} },
        { end: true, to: { y: -1, alpha: 0 } },
      ],
    });
    const { come, stay, leave } = partsOf(w);
    expect(sayStep(w, come[0], "come")).toBe("Fades in, rises");
    expect(stay.map((s) => sayStep(w, s, "stay"))).toEqual(["Grows", "Comes back to rest"]);
    expect(sayStep(w, leave[0], "leave")).toBe("Fades out, rises");
  });

  it("says a letter comes out of its line, and shortens a long list", () => {
    expect(sayPose({ y: 1.2, slot: true }, "in")).toBe("Rises out of its line");
    expect(sayPose({ slot: true, y: 1 }, "out")).toBe("Sinks into its line");
    expect(sayPose({ alpha: 0, y: 1, size: 0.5, turn: 9 }, "in")).toBe("Fades in, rises, grows and more");
    expect(sayPose({ alpha: 1 }, "in")).toBe("Is there at once");
  });

  it("tells when, how long, by what, in which order and how it feels", () => {
    const step = { ...STEP, secs: 0.6, spread: 0.4 };
    expect(sayTiming(step, "come")).toBe("1 s, letter by letter");
    expect(sayTiming({ ...step, at: 2, by: "word", ease: "spring" }, "stay")).toBe(
      "At 2 s, 1 s, word by word, spring",
    );
    expect(sayTiming({ ...step, at: 0.5, by: "all" }, "leave")).toBe("Done 0.5 s early, 0.6 s, all at once");
    expect(sayTiming({ ...step, order: "chance" }, "come")).toBe("1 s, letter by letter, in any order");
  });

  it("names a loop and a distance", () => {
    expect(sayWave(whole({ text: "", waves: [{ what: "turn", shape: "shake" }] }).waves[0])).toBe(
      "Shakes as it turns",
    );
    const round = whole({ text: "", waves: [{ what: "spin", shape: "round" }, { shape: "round" }] }).waves;
    expect(round.map(sayWave)).toEqual(["Keeps spinning round", "Goes on and on up and down"]);
    expect([sayUnit("letters", 1), sayUnit("turns", 12.4), sayUnit("share", 0.255)]).toEqual([
      "100%",
      "12°",
      "26%",
    ]);
  });
});

describe("changing a movement", () => {
  it("adds a step at the playhead, and an entrance that starts out hidden", () => {
    const still = text({});
    expect(addStep(still, "stay", 1.234)?.steps?.[0]).toMatchObject({ at: 1.25, end: false });
    expect(addStep(still, "leave")?.steps?.[0]).toMatchObject({ end: true, to: { alpha: 0 } });
    expect(addStep(still, "come")).toMatchObject({ from: { alpha: 0, y: 0.6 }, steps: [{ at: 0, to: {} }] });
    expect(addStep(text({ from: { x: 1 }, steps: [{}] }), "come")).not.toHaveProperty("from");
  });

  it("stops at the number of steps and loops the engine takes", () => {
    expect(addStep(text({ steps: Array.from({ length: 12 }, () => ({})) }), "stay")).toBeNull();
    expect(addWave(text({ waves: Array.from({ length: 6 }, () => ({})) }))).toBeNull();
  });

  it("puts the text back to rest when its last entrance goes", () => {
    const w = text({ from: { alpha: 0 }, steps: [{}, { end: true, to: { alpha: 0 } }] });
    expect(dropStep(w, 0)).toMatchObject({ from: null, steps: [{ end: true }] });
    expect(dropStep(w, 1)).not.toHaveProperty("from");
  });

  it("changes one step, and one part of a pose", () => {
    const w = text({ steps: [{ secs: 1 }, { secs: 2 }] });
    expect(patchStep(w, 1, { secs: 3 }).steps?.map((s) => s.secs)).toEqual([1, 3]);
    expect(withPose({ y: 1, alpha: 0 }, { x: 2 }, "alpha")).toEqual({ y: 1, x: 2 });
  });
});

describe("how strong a movement is", () => {
  const open = MOTIONS.find((m) => m.key === "wide-open")!;
  const w = text({ ...(open.words as Omit<Words, "text">), motion: open.key });

  it("is read back from the distances, next to the ready-made movement", () => {
    expect(strengthOf(w)).toBeCloseTo(1);
    const more = withStrength(w, 1.5);
    expect(strengthOf(whole({ ...w, ...more } as Words))).toBeCloseTo(1.5, 2);
  });

  it("leaves time, sight and colour alone", () => {
    const more = withStrength(w, 0.5);
    expect(more.from?.alpha).toBe(w.from.alpha);
    expect(more.steps?.map((s) => s.secs)).toEqual(w.steps.map((s) => s.secs));
  });

  it("is not there for a movement of your own", () => {
    expect(strengthOf(text({ from: { y: 1 } }))).toBeNull();
  });
});
