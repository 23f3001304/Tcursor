// @vitest-environment jsdom
import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Look } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { MOTIONS, STYLES, TEXTURES } from "../../../shared/words/recipes";
import type { Words } from "../../../shared/words/types";
import { editsFor, shellProps } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  flip,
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

let app: { text_looks?: unknown[] };
let wrong = "";
vi.mock("../../../shared/ipc", async (all) => ({
  ...(await all<object>()),
  getSettings: () => Promise.resolve(app),
  setSettings: async (s: typeof app) => void (app = s),
  freeTextTry: (words: Words) => (wrong ? Promise.reject(wrong) : Promise.resolve(words)),
}));

useItemPage();
beforeEach(() => {
  app = {};
  wrong = "";
});

const ask = vi.fn();
const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 260))));
const show = async (words: Partial<Words> = {}, tab = "Words", ids = ["k"]) => {
  const looks: Look[] = ids.map((id) => ({
    ...look(id, "free-text", 1000, 5000),
    words: { text: "Hello *there*", ...words },
  }));
  const doc = docWith({ looks });
  const edits = editsFor(doc, { picks: () => ids });
  open({ looks }, ids, { edits, plan: { ...shellProps({}).plan, ask } });
  await act(async () => {});
  choose("Part of the text", tab);
};
const sent = () => ops.map((o) => (o.op === "update_look" ? o.words : o));

it("draws a shape with the words, and changes it", async () => {
  await show({}, "Motion");
  press("Add a shape");
  const tick = [...document.querySelectorAll<HTMLElement>('[role="option"]')];
  act(() => tick.find((o) => o.textContent === "Tick")!.click());
  expect(sent()).toMatchObject([{ marks: [{ shape: "tick", wide: "0.7", who: "all" }] }]);
});

describe("the words of a free text", () => {
  it("are typed in one field, and wait for a pause", async () => {
    await show();
    type(named("Words")!.querySelector("textarea") ?? named("Words")!, "Hi", false);
    expect(ops).toEqual([]);
    await settle();
    expect(sent()).toEqual([{ text: "Hi" }]);
  });

  it("change one thing at a time", async () => {
    await show();
    choose("Case", "AA");
    choose("Shown", "Words");
    flip("Lines of one length");
    expect(sent()).toEqual([{ face: { case: "upper" } }, { show: "word" }, { face: { block: true } }]);
  });

  it("bend as soon as they lie on an arc, and say what does nothing yet", async () => {
    await show({ spot: { bend: 0 } });
    expect(slider("Bend")!.getAttribute("aria-disabled")).toBe("true");
    choose("Shape", "Arc");
    expect(sent()).toEqual([{ spot: { path: "arc", bend: 0.5 } }]);
  });

  it("cannot be widened in letters that come in one width", async () => {
    await show({ face: { font: "typewriter" } });
    expect(slider("Width")!.getAttribute("aria-disabled")).toBe("true");
    await show();
    expect(shownAt("Width")).toBe(100);
  });
});

describe("the look", () => {
  it("takes a ready style and a ready texture, and gives the texture back", async () => {
    await show({ ink: { stuff: { look: TEXTURES[0].key } } }, "Look");
    expect(lit("Texture")).toEqual([TEXTURES[0].name]);
    choose("Style", STYLES[1].name);
    choose("Texture", "None");
    expect(sent()).toEqual([{ style: STYLES[1].key }, { ink: { stuff: null } }]);
  });

  it("shows a formula that does not work, and does not keep it", async () => {
    await show({}, "Look");
    wrong = "There is no name 'z'";
    const field = document.querySelector<HTMLTextAreaElement>('[aria-label="Formula: Colour"]')!;
    type(field, "z + 1", false);
    await settle();
    expect(document.querySelector('[role="alert"]')!.textContent).toContain("There is no name");
    expect(ops).toEqual([]);
    wrong = "";
    type(field, "x + 1", false);
    await settle();
    expect(document.querySelector('[role="alert"]')).toBeNull();
    expect(sent()).toEqual([{ ink: { stuff: { tone: "x + 1" } } }]);
  });

  it("can be faded and lit, without opening anything", async () => {
    await show({ ink: { alpha: 0.4 } }, "Look");
    expect(shownAt("Opacity")).toBe(40);
    key("Opacity", "ArrowLeft");
    key("Brightness", "ArrowRight");
    expect(sent()).toEqual([{ ink: { alpha: 0.39 } }, { ink: { light: 1.01 } }]);
  });

  it("dims and blurs the picture behind it", async () => {
    await show({}, "Look");
    key("Dim the picture", "End");
    key("Blur the picture", "ArrowRight");
    expect(sent()).toEqual([{ behind: { dark: 1 } }, { behind: { soft: 0.01 } }]);
  });

  it("lies on a background, which can be thinned and taken away again", async () => {
    await show({}, "Look");
    expect(slider("Background opacity")).toBeNull();
    press("Background: one more");
    await show({ behind: { tone: "#e8432d" } }, "Look");
    expect(slider("Dim the picture")).toBeNull();
    key("Background opacity", "ArrowLeft");
    press("Background: one less");
    expect(sent()).toEqual([
      { behind: { tone: "#0e1a2f" } },
      { behind: { much: 0.99 } },
      { behind: { much: 0 } },
    ]);
  });

  it("is kept under a name, used again and taken out", async () => {
    await show({ ink: { glow: 0.5 } }, "Look");
    press("Save this look");
    type(document.querySelector<HTMLInputElement>('[aria-label="Name for this look"]')!, "Ours", false);
    await act(async () => button("Save")!.click());
    await settle();
    expect(app.text_looks).toMatchObject([{ name: "Ours", words: { ink: { glow: 0.5 } } }]);
    expect(text()).toContain("Yours");
    act(() => document.querySelector<HTMLElement>('[title^="Use Ours"]')!.click());
    expect(sent()[0]).toMatchObject({ ink: { glow: 0.5 } });
  });
});

describe("the motion", () => {
  const motion = {
    steps: [
      { secs: 0.6, spread: 0.3 },
      { end: true, secs: 0.4 },
    ],
    from: { y: 1 },
  };

  it("takes a ready one, or none", async () => {
    await show(motion as Partial<Words>, "Motion");
    choose("Motion", MOTIONS[0].name);
    choose("Motion", "Still");
    expect(sent()[0]).toEqual({ motion: MOTIONS[0].key });
    expect(sent()[1]).toMatchObject({ motion: null, steps: null, waves: null });
  });

  it("opens a step, changes it and takes it out", async () => {
    await show(motion as Partial<Words>, "Motion");
    act(() => document.querySelector<HTMLElement>(".e-act-head")!.click());
    key("Down", "ArrowRight");
    await settle();
    const [change] = sent() as { from: { y: number } }[];
    expect(change.from.y).toBeGreaterThan(1);
    ops.length = 0;
    press("Remove this");
    expect(sent()).toEqual([{ from: null, steps: [expect.objectContaining({ end: true })] }]);
  });

  it("is only changed as a whole for more than one text", async () => {
    await show(motion as Partial<Words>, "Motion", ["k", "l"]);
    expect(text()).not.toContain("Comes in");
    choose("Motion", MOTIONS[0].name);
    expect(sent()).toHaveLength(1);
  });
});

it("asks the assistant with what is typed in the line at the top", async () => {
  await show();
  const line = document.querySelector<HTMLInputElement>('[aria-label="Describe a change of this text"]')!;
  type(line, " make it melt ", false);
  press("Ask for it");
  expect(ask).toHaveBeenCalledWith("make it melt");
});
