// @vitest-environment jsdom
import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { stored } from "../../../shared/art/art.fixture";
import type { Art, ArtChange, Row } from "../../../shared/art/types";
import { look } from "../../../shared/looks/look.fixture";
import { writeDisclosure } from "../../controls/Controls";
import { startAsk } from "../../ask/startAsk";
import { MenuHost } from "../../menu/MenuHost";
import { editsFor } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  fromPicker,
  key,
  named,
  open,
  ops,
  press,
  slider,
  text,
  type,
  useItemPage,
} from "../parts/itemFixture";

let wrong = "";
const kept: string[] = [];
vi.mock("../../../shared/ipc/graphics", async (all) => ({
  ...(await all<object>()),
  graphicTry: (art: Art, _: ArtChange) => (wrong ? Promise.reject(wrong) : Promise.resolve(art)),
  graphicIcons: async (words: string) => [
    { name: words || "star", lines: ["M0 0"] },
    { name: "rocket", lines: [] },
  ],
  assetList: async () => [],
  assetKeep: async (_: Art, name: string) => (kept.push(name), { id: "a1", name, kind: "drawing" }),
}));
vi.mock("../../ask/startAsk", () => ({ startAsk: vi.fn(), useAskStart: () => {} }));

useItemPage();
beforeEach(() => {
  wrong = "";
  kept.length = 0;
  for (const id of ["graphic-style", "graphic-tones", "graphic-layers"]) writeDisclosure(id, true);
});

const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 260))));
const show = async (graphic: string, over: Partial<Art> = {}, ids = ["g"]) => {
  const looks = ids.map((id) => look(id, "graphic", 1000, 5000, { art: stored(graphic, over) }));
  const doc = docWith({ looks });
  const apply = async (op: (typeof ops)[number]) => (ops.push(op), doc);
  open(
    { looks },
    ids,
    { edits: editsFor(doc, { picks: () => ids, apply, doc: () => doc, dur: () => 20_000 }) },
    MenuHost,
  );
  await act(async () => {});
};
const sent = () => ops.map((o) => (o.op === "update_look" ? o.art! : (o as ArtChange)));
const last = () => sent()[ops.length - 1];
const field = (label: string) => document.querySelector<HTMLInputElement>(`[aria-label="${label}"]`)!;
const write = async (label: string, value: string) => {
  type(field(label), value);
  await settle();
};
const layer = (name: string) =>
  act(async () =>
    [...document.querySelectorAll<HTMLElement>(".e-act-head")]
      .find((h) => h.textContent!.startsWith(name))!
      .click(),
  );

describe("the words of a graphic", () => {
  it("are typed as they are read, and a number still counts up", async () => {
    await show("big-number");
    type(named("Value")!.querySelector("textarea") ?? named("Value")!, "4,000");
    await settle();
    expect(sent()).toEqual([{ parts: { value: { text: "{0>4,000}" } } }]);
  });

  it("say why a change did not work, and send nothing", async () => {
    await show("bars");
    wrong = "There is no part with that name.";
    type(named("Title")!.querySelector("textarea") ?? named("Title")!, "New");
    await settle();
    expect(text()).toContain(wrong);
    expect(ops).toEqual([]);
  });
});

describe("the table of a graphic", () => {
  it("takes a new value, but nothing that is not a number", async () => {
    await show("bars");
    await write("Row 2, value", "nine");
    expect(ops).toEqual([]);
    await write("Row 2, value", "9.5");
    expect(sent()).toMatchObject([{ data: { rows: [{}, { name: "Recording", value: 9.5 }, {}, {}] } }]);
  });

  it("does not lose the first of two quick changes", async () => {
    await show("bars");
    type(field("Row 1, value"), "20");
    type(field("Row 2, value"), "10");
    await settle();
    expect(last()).toMatchObject({ data: { rows: [{ value: 20 }, { value: 10 }, {}, {}] } });
  });

  it("gets a row, loses one, and moves one", async () => {
    await show("bars");
    await act(async () => press("Add a row"));
    expect(sent()[0].data!.rows).toHaveLength(5);
    await act(async () => field("More for row 1").click());
    await act(async () => menuRow("Move down").click());
    const names = (sent()[1].data!.rows as Row[]).map((r) => r.name);
    expect(names.slice(0, 2)).toEqual(["Recording", "Editing"]);
    await act(async () => field("More for row 1").click());
    await act(async () => menuRow("Stands out").click());
    expect(sent()[2]).toEqual({ parts: { chart: { chart: { focus: [] } } } });
  });

  it("changes the icon of a row", async () => {
    await show("steps");
    await act(async () => field("Icon of row 1").click());
    await act(async () =>
      document.querySelector<HTMLElement>('[role="radio"][aria-label="rocket"]')!.click(),
    );
    expect(sent()).toMatchObject([{ data: { steps: [{ icon: "rocket" }, {}, {}] } }]);
  });
});
const menuRow = (name: string) =>
  [...document.querySelectorAll<HTMLElement>("[role^=menuitem]")]
    .reverse()
    .find((b) => b.textContent === name)!;

describe("the look of a graphic", () => {
  it("changes its style and its background", async () => {
    await show("bars");
    await act(async () => choose("Style", "Poster"));
    await act(async () => choose("Background", "Dim"));
    await act(async () => choose("Background", "Nothing"));
    await act(async () => choose("Lies on", "Window"));
    expect(sent()).toEqual([
      { style: "swiss" },
      { behind: { tone: null, much: null, dark: 0.5, soft: 0.5 } },
      { behind: null },
      { hold: "window" },
    ]);
  });

  it("goes back to the colours of the style only when it has others", async () => {
    await show("bars");
    expect(button("Back to the colours of the style")!.disabled).toBe(true);
    await show("bars", { tones: { accent: "#123456" } });
    await act(async () => press("Back to the colours of the style"));
    expect(sent()).toEqual([{ font: null, tones: { accent: null } }]);
  });

  it("dims the picture in one place only", async () => {
    await show("progress");
    expect(document.querySelectorAll('[role="slider"][aria-label="Dim the picture"]')).toHaveLength(1);
  });
});

describe("the layers of a graphic", () => {
  it("lists its parts from the top one down, and changes one of them", async () => {
    await show("bars");
    const names = [...document.querySelectorAll(".e-layer strong")].map((b) => b.textContent);
    expect(names).toEqual(["Source", "Chart", "Line below", "Title"]);
    await layer("Chart");
    await act(async () => key("Up and down", "End"));
    await settle();
    expect(last()).toEqual({ parts: { chart: { y: 990 } } });
  });

  it("does not write over a number that moves by itself until that is asked for", async () => {
    await show("friend");
    await layer("Arm right");
    expect(text()).toContain("Moves by itself");
    expect(document.querySelectorAll('[role="slider"][aria-label="Turn"]')).toHaveLength(0);
    await act(async () => field("Set turn by hand").click());
    expect(sent()).toEqual([{ parts: { "arm-right": { turn: expect.any(Number) } } }]);
  });

  it("takes a part away", async () => {
    await show("bars");
    await layer("Source");
    await act(async () => press("Remove this"));
    expect(sent()).toEqual([{ parts: { source: null } }]);
  });
});

describe("the whole graphic", () => {
  it("is swapped, kept for later, and handed to the AI", async () => {
    await show("bars");
    fromPicker("Swap for another graphic", "Columns");
    await act(async () => {});
    expect(sent()[0]).toMatchObject({ like: "columns" });
    await act(async () => press("Keep for later"));
    await act(async () => press("Save"));
    expect(kept).toEqual(["Bars"]);
    expect(text()).toContain('"Bars" is in Graphics, under Yours.');
    press("Ask the AI to change it");
    expect(startAsk).toHaveBeenCalledWith("Change this graphic: ");
  });

  it("shows only what several have in common", async () => {
    await show("bars", {}, ["g", "h"]);
    expect(field("Row 1, value")).toBeNull();
    expect(slider("Opacity")).not.toBeNull();
    expect(button("Keep for later")).toBeUndefined();
  });
});
