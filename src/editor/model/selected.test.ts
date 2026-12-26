import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../shared/edit";
import { pickedOf, selectedClip, spanFor } from "./selected";

const DOC = {
  zooms: [
    {
      id: "z0",
      start_ms: 0,
      end_ms: 1000,
      target: "cursor",
      scale: 2,
      easing: "smooth",
      zoom_in_ms: 350,
      zoom_out_ms: 450,
      layer: 0,
    },
  ],
  effects: [
    { id: "fx0", kind: "spotlight", start_ms: 0, end_ms: 2000, fade_in_ms: 250, fade_out_ms: 250, layer: 0 },
    {
      id: "mk0",
      kind: "blur",
      start_ms: 0,
      end_ms: 3000,
      fade_in_ms: 250,
      fade_out_ms: 250,
      layer: 0,
      rect: [0.35, 0.4, 0.3, 0.2],
    },
  ],
  layout: [],
  camera_moves: [],
  texts: [
    {
      id: "t0",
      start_ms: 2000,
      end_ms: 5000,
      kind: "lower_third",
      text: "Hemang",
      sub: "Owner",
      style: "bar",
      pos: "bottom_left",
      offset: [0, 0],
      size: "m",
      anim_in: "slide",
      anim_out: "fade",
      in_ms: 420,
      out_ms: 420,
      easing: "smooth",
    },
  ],
  clips: [
    { id: "cl0", src_in_ms: 0, src_out_ms: 4000, transition_in_ms: 0 },
    { id: "cl1", src_in_ms: 4000, src_out_ms: 9000, transition_in_ms: 0 },
  ],
  cuts: [{ id: "c0", start_ms: 1000, end_ms: 2500 }],
  speed: [{ id: "s0", start_ms: 3000, end_ms: 5000, factor: 2 }],
  aspect: "source",
  trim: { in_ms: 0, out_ms: 0 },
  settings: {
    ai_model: "",
    cursor: {},
    clickfx: {},
    zoom: {},
    appearance: {},
    ui: {},
    motion: { preset: "soft", easing: "smooth", easing_out: "smooth" },
  },
} as unknown as EditDoc;

describe("selectedClip (what the sidebar exists for)", () => {
  it("is null with no selection at all, which is the collapsed sidebar", () => {
    expect(selectedClip(DOC, null)).toBeNull();
    expect(selectedClip(DOC, "")).toBeNull();
  });

  it("is null for a stale id that matches nothing, so a deleted clip collapses it too", () => {
    expect(selectedClip(DOC, "z-gone")).toBeNull();
  });

  it("names the kind and hands back the clip itself for each lane", () => {
    expect(selectedClip(DOC, "z0")).toEqual({ kind: "zoom", zoom: DOC.zooms[0] });
    expect(selectedClip(DOC, "c0")).toEqual({ kind: "cut", cut: DOC.cuts[0] });
    expect(selectedClip(DOC, "s0")).toEqual({ kind: "speed", speed: DOC.speed[0] });
    expect(selectedClip(DOC, "t0")).toEqual({ kind: "text", text: DOC.texts[0] });
    expect(selectedClip(DOC, "cl0")).toEqual({ kind: "clip", clip: DOC.clips[0] });
  });

  it("splits the one effects list by kind, so a mask is not a spotlight", () => {
    expect(selectedClip(DOC, "fx0")).toEqual({ kind: "fx", effect: DOC.effects[0] });
    expect(selectedClip(DOC, "mk0")).toEqual({ kind: "mask", effect: DOC.effects[1] });
  });
});

describe("pickedOf", () => {
  it("names one thing by its own word and several of a kind by count", () => {
    expect(pickedOf(DOC, ["t0"])?.label).toBe("Lower third");
    expect(pickedOf(DOC, ["cl0", "cl1"])).toMatchObject({ label: "2 clips", same: true });
  });

  it("does not call a blur and a spotlight the same kind", () => {
    expect(pickedOf(DOC, ["fx0", "mk0"])).toMatchObject({ label: "2 things", same: false });
  });

  it("drops ids that no longer exist, and is null when none are left", () => {
    expect(pickedOf(DOC, ["gone", "z0"])?.hits).toHaveLength(1);
    expect(pickedOf(DOC, ["gone"])).toBeNull();
  });

  it("gives the time a thing covers", () => {
    expect(spanFor(pickedOf(DOC, ["s0"])!.first)).toEqual([3000, 5000]);
  });
});
