// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import type { Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { key, open, ops, press, shownAt, slider, useItemPage } from "../parts/itemFixture";

useItemPage();

const show = (looks: Look[]) => open({ looks }, [looks[0].id]);
const k = (name: string, over: Partial<Look> = {}) => look("k", name, 1000, 5000, over);

describe("the words of a ready-made look", () => {
  it("can be faded, lit, sized and moved, and the picture behind them dimmed", () => {
    show([k("poster", { stand: { alpha: 0.5 } })]);
    expect(shownAt("Opacity")).toBe(50);
    key("Opacity", "ArrowLeft");
    key("Brightness", "ArrowRight");
    key("Size", "ArrowRight");
    key("Dim the picture", "End");
    press("Place");
    key("Left and right", "ArrowRight");
    key("Turn", "ArrowLeft");
    const all = ops.map((o) => o.op === "update_look" && o.stand);
    expect(all).toEqual([
      { alpha: 0.49 },
      { light: 1.01 },
      { size: 1.01 },
      { dark: 1 },
      { at: [0.01, 0] },
      { turn: -1 },
    ]);
  });

  it("begin with what the look does to the picture", () => {
    show([k("title")]);
    expect(shownAt("Dim the picture")).toBe(Math.round((entryOf("title")!.behind?.dark ?? 0) * 100));
  });

  it("have a page of their own when they are free, and others have no words to move", () => {
    show([k("tilt")]);
    expect(slider("Opacity")).toBeNull();
  });
});
