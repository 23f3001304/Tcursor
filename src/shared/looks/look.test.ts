import { describe, expect, it } from "vitest";
import { entryOf, lookName, LOOKS, type LookEntry } from "./catalog";
import { madeOf, readyOf } from "../made/recipes";
import {
  coverOf,
  hasStrength,
  isChanged,
  naturalMs,
  settingsShown,
  titleOf,
  valueOf,
  wholeIn,
  wholeOf,
} from "./look";
import { look } from "./look.fixture";

const tilt = entryOf("tilt")!;

describe("the settings of an effect", () => {
  it("shows the first value until there is an own one", () => {
    const s = tilt.set[0];
    expect(valueOf(undefined, s)).toBe(s.first);
    expect(valueOf({ [s.key]: "own" }, s)).toBe("own");
  });

  it("shows a setting that hangs on another only while that one holds", () => {
    const entry = LOOKS.find((e) => e.set.some((s) => s.when))!;
    const hung = entry.set.find((s) => s.when)!;
    const { key, is } = hung.when!;
    const has = (value: string) => settingsShown(entry as LookEntry, { [key]: value }).includes(hung);
    expect([has(is), has("something else")]).toEqual([true, false]);
  });

  it("knows how long an effect takes by itself", () => {
    expect(naturalMs(tilt)).toBe(tilt.secs * 1000);
  });

  it("is changed by a strength, a setting, a part or a moment, not by its place in time", () => {
    const k = look("a", "tilt", 1000, 5000);
    expect(isChanged(k)).toBe(false);
    expect(isChanged({ ...k, set: {} })).toBe(false);
    expect(isChanged({ ...k, strength: 0.7 })).toBe(true);
    expect(isChanged({ ...k, set: { shine: 0.1 } })).toBe(true);
    expect(isChanged({ ...k, stills: [100] })).toBe(true);
  });
});

describe("an effect that somebody made", () => {
  const made = { ...madeOf(readyOf("one-bit")!), like: "one-bit" };
  const k = look("a", "made-picture", 0, 1000, { made });

  it("goes by its own name, a text by what it is", () => {
    expect(titleOf(k)).toBe("One bit");
    expect(titleOf({ ...k, made: { ...made, name: "" } })).toBe(lookName(k.look));
    expect(titleOf({ ...k, look: "free-text" })).toBe("Text");
  });

  it("is changed when it is not the ready-made one any more", () => {
    expect(isChanged(k)).toBe(false);
    expect(isChanged({ ...k, made: { ...made, come: 2 } })).toBe(true);
    expect(isChanged({ ...k, made: { ...made, come: 2, like: undefined } })).toBe(false);
  });

  it("has a strength only when a formula asks for it", () => {
    expect([hasStrength(k), hasStrength(look("b", "tilt", 0, 1000))]).toEqual([false, true]);
    expect(hasStrength({ ...k, made: { ...made, parts: [{ pixels: { gain: "s" } }] } })).toBe(true);
  });
});

describe("what is on for the whole video", () => {
  const whole = { whole: true };
  const all = [
    look("a", "ink", 0, 100, whole),
    look("b", "sparks", 0, 100, whole),
    look("c", "ink", 0, 100),
    look("d", "sunlight", 0, 100, whole),
  ];
  it("is found by its name and by its place, but never a block", () => {
    expect(wholeOf(all, "ink").map((k) => k.id)).toEqual(["a"]);
    expect(wholeOf(all, "confetti")).toEqual([]);
    expect(wholeIn(all, "click").map((k) => k.id)).toEqual(["a", "b"]);
  });
});

describe("which change-over shows", () => {
  it("says a higher row covers a lower one, and how far", () => {
    const low = look("low", "burn", 0, 4000);
    const high = look("high", "melt", 2000, 9000, { layer: 1 });
    expect(coverOf(low, [low, high])).toMatchObject({ by: { id: "high" }, full: false });
    expect(coverOf({ ...low, start_ms: 2500 }, [low, high])).toMatchObject({ full: true });
    expect(coverOf(high, [low, high])).toBeNull();
  });

  it("lets the later start win on one row", () => {
    const first = look("first", "burn", 0, 4000);
    const next = look("next", "melt", 1000, 3000);
    expect(coverOf(first, [first, next])?.by.id).toBe("next");
    expect(coverOf(next, [first, next])).toBeNull();
  });

  it("lets all other effects run together, also two of one place", () => {
    const tilted = look("k", "tilt", 0, 4000);
    const cloth = look("c", "cloth", 0, 4000, { layer: 1 });
    const change = look("b", "burn", 0, 4000, { layer: 3 });
    expect(coverOf(tilted, [tilted, cloth, change])).toBeNull();
    expect(coverOf(cloth, [tilted, cloth, change])).toBeNull();
    expect(coverOf(change, [tilted, cloth, change])).toBeNull();
  });
});
