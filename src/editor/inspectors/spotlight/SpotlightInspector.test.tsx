// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import type { ClickFxSettings } from "../../../hud/settings/settings";
import {
  button,
  choose,
  CLICKFX,
  flip,
  FX,
  key,
  lit,
  named,
  open,
  ops,
  press,
  shownAt,
  useItemPage,
} from "../parts/itemFixture";
import { lookOf, sameLook, usualLook } from "./spotlightModel";

useItemPage();
const fx = CLICKFX as unknown as ClickFxSettings;
const saved = () => {
  const saveDocSettings = vi.fn();
  return { saveDocSettings, clickfx: () => saveDocSettings.mock.calls[0][0].clickfx as ClickFxSettings };
};

describe("lookOf", () => {
  it("fills whatever the spotlight does not set from the project", () => {
    expect(lookOf(FX, fx)).toEqual({ mode: "classic", dim: 0.7, radius: 0.15, feather: 0.08 });
    expect(lookOf({ ...FX, dim: 0.4, mode: "halo" }, fx)).toMatchObject({
      mode: "halo",
      dim: 0.4,
      radius: 0.15,
    });
  });

  it("treats a mode it does not know, such as global, as the project's", () => {
    expect(lookOf({ ...FX, mode: "global" }, fx).mode).toBe("classic");
  });

  it("calls two looks the same within a rounding error", () => {
    const usual = usualLook(fx);
    expect(sameLook(usual, { ...usual, dim: 0.7001 })).toBe(true);
    expect(sameLook(usual, { ...usual, dim: 0.71 })).toBe(false);
    expect(sameLook(usual, { ...usual, mode: "blur" })).toBe(false);
  });
});

describe("the spotlight page", () => {
  it("shows the project's values, and writes the spotlight's own on a change", () => {
    open({ effects: [FX] }, ["e1"]);
    expect([shownAt("Darkness"), shownAt("Circle"), shownAt("Soft edge")]).toEqual([70, 15, 8]);
    expect(lit("Look")).toEqual(["Classic"]);
    key("Darkness", "End");
    choose("Look", "Halo");
    expect(ops).toEqual([
      { op: "update_effect", id: "e1", dim: 0.9 },
      { op: "update_effect", id: "e1", mode: "halo" },
    ]);
  });

  it("goes back to the project's values with one button, shown only when they differ", () => {
    open({ effects: [FX] }, ["e1"]);
    expect(button("Use the usual settings")).toBeUndefined();
    open({ effects: [{ ...FX, dim: 0.4 }] }, ["e1"]);
    press("Use the usual settings");
    expect(ops).toEqual([
      { op: "update_effect", id: "e1", mode: "global", dim: -1, radius: -1, feather: -1 },
    ]);
  });

  it("saves this look as the project's", () => {
    const { saveDocSettings, clickfx } = saved();
    open({ effects: [{ ...FX, dim: 0.4, mode: "blur" }] }, ["e1"], { saveDocSettings });
    press("Save as the usual settings");
    expect(clickfx()).toEqual({ ...CLICKFX, spotlight_mode: "blur", spotlight_dim: 0.4 });
    expect(ops).toEqual([]);
  });

  it("offers a glow only for the looks that have one", () => {
    const { saveDocSettings, clickfx } = saved();
    open({ effects: [FX] }, ["e1"], { saveDocSettings });
    expect(named("Glow")).toBeNull();
    open({ effects: [{ ...FX, mode: "nebula" }] }, ["e1"], { saveDocSettings });
    choose("Glow", "Green");
    expect(clickfx().spotlight_tint).toEqual([34, 197, 94]);
  });

  it("dims the camera only when there is one", () => {
    const { saveDocSettings, clickfx } = saved();
    open({ effects: [FX] }, ["e1"], { saveDocSettings });
    expect(named("Dim the camera")).toBeNull();
    open({ effects: [FX] }, ["e1"], { saveDocSettings, hasWebcam: true });
    flip("Dim the camera");
    expect(clickfx().spotlight_dim_camera).toBe(false);
  });
});
