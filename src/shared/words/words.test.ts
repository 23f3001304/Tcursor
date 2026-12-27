import { describe, expect, it } from "vitest";
import full from "../../../src-tauri/src/edit/words/full.json";
import { FUNCTIONS, OF_AIR, OF_MARK, OF_PLAY, OF_STUFF, OF_WARP } from "./kinds/formula";
import { MOTION_GROUPS, MOTIONS, STYLES, TEXT_GROUPS, TEXTS, TEXTURES } from "./recipes";
import { FINISH, MARK, PLAIN, PLAY, REST, STEP, STUFF, WAVE, whole } from "./words";

const keys = (o: object) => Object.keys(o).sort();

describe("free text", () => {
  it("knows the same keys as the engine", () => {
    expect(keys(PLAIN)).toEqual(keys(full));
    for (const part of ["face", "ink", "accent", "back", "spot", "warp", "air", "echo", "behind"] as const)
      expect(keys(PLAIN[part]), part).toEqual(keys(full[part]));
    expect(keys(STUFF)).toEqual(keys(full.ink.stuff));
    expect(keys(FINISH)).toEqual(keys(full.finish[0]));
    expect(keys(REST)).toEqual(keys(full.from));
    expect(keys(STEP)).toEqual(keys(full.steps[0]));
    expect(keys(WAVE)).toEqual(keys(full.waves[0]));
    expect(keys(PLAY)).toEqual(keys(full.play[0]));
    expect(keys(MARK)).toEqual(keys(full.marks[0]));
  });

  it("fills in what a project left out", () => {
    const w = whole({ text: "Hi", ink: { rim: 0.4, stuff: { bevel: 0.2 } }, steps: [{ secs: 2 }] });
    expect([w.ink.rim, w.ink.shadow, w.face.weight]).toEqual([0.4, 0.5, 700]);
    expect(w.ink.stuff).toEqual({ ...STUFF, bevel: 0.2 });
    expect(w.steps[0]).toEqual({ ...STEP, secs: 2 });
    expect(whole(undefined)).toBe(PLAIN);
  });

  it("fills in the parts that are formulas and copies", () => {
    const w = whole({ text: "Hi", play: [{ y: "sin(t)" }], warp: { x: "u" }, echo: { many: 3 } });
    expect(w.play).toEqual([{ ...PLAY, y: "sin(t)" }]);
    expect([w.warp, w.echo.many, w.echo.fade]).toEqual([{ x: "u", y: "" }, 3, 0.3]);
    expect([w.accent.stuff, w.air.light]).toEqual([null, false]);
    expect(whole({ text: "Hi", accent: { stuff: { tone: "r" } } }).accent.stuff).toEqual({
      ...STUFF,
      tone: "r",
    });
  });

  it("explains every name once", () => {
    for (const all of [OF_STUFF, OF_WARP, OF_AIR, OF_PLAY, OF_MARK]) {
      const names = all.map(([name]) => name);
      expect(new Set(names).size).toBe(names.length);
    }
    expect(OF_STUFF.map(([n]) => n)).toEqual(["x", "y", "u", "v", "e", "t", "i", "r", "p"]);
    expect(OF_AIR.map(([n]) => n)).toEqual([...OF_WARP.map(([n]) => n), "on", "near"]);
    expect([OF_WARP, OF_PLAY, OF_MARK].map((all) => all.length)).toEqual([13, 28, 32]);
    expect(new Set(FUNCTIONS).size).toBe(FUNCTIONS.length);
  });

  it("has recipes that point to each other", () => {
    const has = (all: readonly { key: string }[], key: unknown) => all.some((r) => r.key === key);
    for (const m of MOTIONS) expect(has(MOTION_GROUPS, m.group), m.key).toBe(true);
    for (const { key, group, words } of TEXTS) {
      expect(has(TEXT_GROUPS, group), key).toBe(true);
      expect(has(STYLES, words.style ?? STYLES[0].key), key).toBe(true);
      expect(has(MOTIONS, words.motion ?? MOTIONS[0].key), key).toBe(true);
    }
    for (const t of TEXTURES) expect(keys(STUFF), t.key).toEqual(expect.arrayContaining(keys(t.words.stuff)));
  });
});
