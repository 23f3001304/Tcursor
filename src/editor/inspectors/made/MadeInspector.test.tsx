// @vitest-environment jsdom
import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OwnEffect } from "../../../hud/settings/settings";
import type { EditOp, Look } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../shared/made/recipes";
import type { Made, MadeChange } from "../../../shared/made/types";
import { writeDisclosure } from "../../controls/Controls";
import { editsFor, shellProps } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  fromPicker,
  key,
  lit,
  named,
  open,
  ops,
  press,
  shownAt,
  slider,
  text,
  type,
  useItemPage,
} from "../parts/itemFixture";

let app: { own_effects?: OwnEffect[] };
let wrong = "";
vi.mock("../../../shared/ipc", async (all) => ({
  ...(await all<object>()),
  lookStills: async () => [],
  getSettings: () => Promise.resolve(app),
  setSettings: async (s: typeof app) => void (app = s),
  madeTry: (made: Made, change: MadeChange) =>
    wrong ? Promise.reject(wrong) : Promise.resolve({ ...made, ...change }),
}));

useItemPage();
beforeEach(() => {
  for (const id of ["made-formulas", "made-start", "made-help"]) writeDisclosure(id, true);
  [app, wrong] = [{}, ""];
});

const film: Made = { ...madeOf(readyOf("film-look")!), like: "film-look" } as Made;
const k = (made: Made = film, over: Partial<Look> = {}) =>
  look("k", `made-${made.on}`, 1000, 5000, { made, ...over });
const ask = vi.fn();
const done: EditOp[] = [];
const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 260))));
const show = async (looks: Look[], ids = [looks[0].id]) => {
  done.length = 0;
  const doc = docWith({ looks });
  const edits = editsFor(doc, { apply: async (op) => (done.push(op), doc), picks: () => ids });
  open({ looks }, ids, { edits, plan: { ...shellProps({}).plan, ask } });
  await act(async () => {});
};
const field = (name: string) => document.querySelector<HTMLElement>(`[aria-label="${name}"]`)!;
const withGain = (gain: string): Made => ({ ...film, knobs: [], parts: [{ pixels: { gain } }] });

describe("the page of an effect that somebody made", () => {
  it("says what it does and shows its sliders with the values they have", async () => {
    await show([k(film, { set: { halo: 0.75 } })]);
    expect(text()).toContain(film.say);
    expect([shownAt("Halo"), shownAt("Grain")]).toEqual([75, 40]);
    expect(slider("Strength")).toBeNull();
  });

  it("moves a slider, and puts it back with a double click", async () => {
    await show([k(film, { set: { halo: 0.75 } })]);
    key("Halo", "ArrowRight");
    act(() => void slider("Halo")!.dispatchEvent(new MouseEvent("dblclick", { bubbles: true })));
    expect(ops).toMatchObject([{ set: { halo: 0.76 } }, { set: { halo: null } }]);
  });

  it("writes the word of an effect in letters of its own", async () => {
    await show([k({ ...withGain("word(ax, ay)"), word: { text: "Go", font: "rounded", weight: 900 } })]);
    type(field("Word"), "Invite");
    await settle();
    fromPicker("Letters", "Poster");
    key("Weight", "ArrowLeft");
    expect(ops).toMatchObject([
      { made: { word: { text: "Invite" } } },
      { made: { word: { font: "poster" } } },
      { made: { word: { weight: 899 } } },
    ]);
    expect(named("Place")).toBeNull();
    await show([k()]);
    expect(field("Word")).toBeNull();
  });

  it("shows only what its formulas listen to", async () => {
    await show([k(withGain("1 + s"))]);
    expect(shownAt("Strength")).toBe(60);
    expect([slider("Comes in"), named("Frames"), named("Place")]).toEqual([null, null, null]);
    await show([k(withGain("1 + p * near(0, 0, 1)"))]);
    expect(slider("Strength")).toBeNull();
    expect([slider("Comes in"), named("Frames")].every(Boolean)).toBe(true);
  });

  it("says how it comes and goes", async () => {
    await show([k()]);
    key("Comes in", "ArrowRight");
    choose("Frames", "12");
    expect(ops[0]).toMatchObject({ op: "update_look", made: { come: expect.closeTo(0.55) } });
    expect(ops[1]).toEqual({ op: "update_look", id: "k", made: { fps: 12 } });
    expect(lit("Frames")).toEqual(["Smooth"]);
  });

  it("shows a choice by its names, and the colours of others in one click", async () => {
    await show([k({ ...madeOf(readyOf("dithered")!), like: "dithered" } as Made)]);
    fromPicker("Pattern", "Sand");
    expect(ops[0]).toMatchObject({ set: { pattern: 3 } });
    const colours = document.querySelector('[aria-label="Ready colours"]')!;
    act(() => colours.querySelector("button")!.click());
    expect(ops[1]).toMatchObject({ made: { tones: [expect.any(String), expect.any(String)] } });
  });

  it("offers how far it looks back only to an effect that does", async () => {
    await show([k(withGain("1 + p"))]);
    expect(slider("Looks back")).toBeNull();
    await show([k({ ...withGain("past_lum(x, y, 0.1)"), past: 0.5 })]);
    expect(shownAt("Looks back")).toBe(0.5);
  });

  it("has no whole video and no times for a change-over", async () => {
    await show([k({ ...madeOf(readyOf("dive")!), like: "dive" } as Made)]);
    expect(text()).not.toContain("Whole video");
    expect(slider("How deep")).not.toBeNull();
  });

  it("asks the AI for a change", async () => {
    await show([k()]);
    type(field("Describe a change of this effect"), "warmer", false);
    press("Ask for it");
    expect(ask).toHaveBeenCalledWith("warmer");
  });

  it("starts from another one, or goes back to how it was", async () => {
    await show([k(film, { set: { halo: 1 } })]);
    await act(async () => choose("Start from another", "Edges only"));
    expect(JSON.stringify(done[0])).toContain('"made":{"like":"edges-only"},"set":{"halo":null}');
    await act(async () => button("Reset")!.click());
    expect(JSON.stringify(done[1])).toContain('"made":{"like":"film-look"}');
  });

  it("is kept for every video, under a name of its own", async () => {
    await show([k(film, { set: { halo: 1 } })]);
    press("Keep this effect");
    type(field("Name for this effect"), "My film", false);
    await act(async () => button("Save")!.click());
    expect(app.own_effects).toMatchObject([
      { id: "oe1", name: "My film", secs: 4, made: { like: "film-look" } },
    ]);
    expect(text()).toContain('"My film" is in Effects, under Yours.');
  });

  it("changes several of one kind at once, without the formulas", async () => {
    await show([k(), { ...k(), id: "m" }], ["k", "m"]);
    key("Halo", "ArrowRight");
    expect(ops[0]).toMatchObject({ op: "batch", ops: [{ id: "k" }, { id: "m" }] });
    expect([button("Keep this effect"), field("Formula: Blur")]).toEqual([undefined, null]);
  });
});

describe("the fold with the formulas", () => {
  it("waits for a pause and keeps what makes sense", async () => {
    await show([k()]);
    type(field("Formula: Blur"), "0.02 * p", false);
    expect(ops).toEqual([]);
    await settle();
    expect(ops[0]).toMatchObject({ made: { parts: [{ pixels: { blur: "0.02 * p", show: "p" } }] } });
  });

  it("says what is wrong under the formula that is wrong, and keeps nothing", async () => {
    wrong = 'The formula "gain" of part 1 makes no sense: a bracket is not closed.';
    await show([k()]);
    type(field("Formula: Blur"), "(p", false);
    await settle();
    const alert = document.querySelector('[role="alert"]')!;
    expect(alert.textContent).toBe("A bracket is not closed.");
    expect(alert.parentElement!.contains(field("Formula: Brightness"))).toBe(true);
    expect([field("Formula: Blur").getAttribute("aria-invalid"), ops]).toEqual([null, []]);
  });

  it("takes the value of a slider along when its short name changes", async () => {
    await show([k(film, { set: { halo: 0.75 } })]);
    press("Halohalo, from 0 to 1.5");
    const short = [...document.querySelectorAll("input")].find((i) => i.value === "halo")!;
    type(short, "ring");
    await settle();
    expect(ops[0]).toMatchObject({ set: { halo: null, ring: 0.75 } });
    expect(JSON.stringify(ops[0])).toContain("dark * ring");
  });

  it("adds a slider and a part", async () => {
    await show([k()]);
    press("Add a slider");
    await settle();
    expect(ops[0]).toMatchObject({
      made: { knobs: expect.arrayContaining([expect.objectContaining({ key: "slider1" })]) },
    });
    press("Sheets");
    await settle();
    expect(ops[1]).toMatchObject({ made: { parts: [{ pixels: {} }, { sheets: { of: "window" } }] } });
  });
});
