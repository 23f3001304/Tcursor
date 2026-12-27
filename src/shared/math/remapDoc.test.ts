import { describe, expect, it } from "vitest";
import type { TextItem } from "../edit";
import { look } from "../looks/look.fixture";
import { identityMap, outDurMs } from "./remap";
import { emptyDoc as base, fixtureMap, spot } from "./remap.fixture";
import { remapDoc } from "./remapDoc";

describe("remapDoc (parity with edit::remap_doc)", () => {
  it("moves regions to the output clock and keeps their durations and ids", () => {
    const d = base();
    d.zooms.push({
      id: "z0",
      start_ms: 2200,
      end_ms: 3200,
      target: "cursor",
      scale: 2,
      easing: "smooth",
      zoom_in_ms: 350,
      zoom_out_ms: 450,
      layer: 0,
    });
    const r = remapDoc(d, fixtureMap());
    expect([r.zooms[0].start_ms, r.zooms[0].end_ms]).toEqual([700, 1350]);
    expect([r.zooms[0].zoom_in_ms, r.zooms[0].zoom_out_ms]).toEqual([350, 450]);
    expect(r.zooms[0].id).toBe("z0");
  });

  it("moves captions and their own word timings onto the output clock", () => {
    const d = base();
    d.captions.push({
      id: "c0",
      start_ms: 2200,
      end_ms: 3200,
      text: "hello world",
      words: [
        { start_ms: 2200, end_ms: 2600, text: "hello" },
        { start_ms: 2600, end_ms: 3200, text: "world" },
      ],
    });
    d.captions.push({ id: "c1", start_ms: 1100, end_ms: 1900, text: "gone", words: [] });
    const r = remapDoc(d, fixtureMap());
    expect(r.captions.map((c) => [c.id, c.start_ms, c.end_ms])).toEqual([["c0", 700, 1350]]);
    expect(r.captions[0].words.map((w) => [w.start_ms, w.end_ms])).toEqual([
      [700, 1050],
      [1050, 1350],
    ]);
  });

  it("drops a region entirely inside a cut and shrinks one straddling it", () => {
    const d = base();
    d.effects.push(spot("e0", 1100, 1900), spot("e1", 800, 2200));
    const r = remapDoc(d, fixtureMap());
    expect(r.effects.map((e) => [e.id, e.start_ms, e.end_ms])).toEqual([["e1", 300, 700]]);
  });

  it("moves an effect with its place in the picture, and drops one inside a cut", () => {
    const d = base();
    d.looks.push(look("k0", "tilt", 2200, 3200, { set: { from: "right" } }), look("k1", "tilt", 1100, 1900));
    const r = remapDoc(d, fixtureMap());
    expect(r.looks).toEqual([look("k0", "tilt", 700, 1350, { set: { from: "right" } })]);
  });

  it("keeps an effect over a cut in one piece", () => {
    const d = base();
    d.looks.push(look("k0", "tilt", 800, 2200));
    expect(remapDoc(d, fixtureMap()).looks.map((k) => [k.start_ms, k.end_ms])).toEqual([[300, 700]]);
  });

  it("stretches an effect for the whole video over all of the output", () => {
    const d = base();
    d.looks.push(look("k0", "sunlight", 1100, 1900, { whole: true }));
    const [k] = remapDoc(d, fixtureMap()).looks;
    expect([k.start_ms, k.end_ms]).toEqual([0, outDurMs(fixtureMap())]);
  });

  it("reads a project from before there were effects like these", () => {
    const { looks: _, ...old } = base();
    expect(remapDoc(old as never, fixtureMap()).looks).toEqual([]);
  });

  it("maps camera moves and clears the consumed fields", () => {
    const d = base();
    d.trim = { in_ms: 500, out_ms: 9000 };
    d.cuts.push({ id: "c0", start_ms: 1000, end_ms: 2000 });
    d.speed.push({ id: "s0", start_ms: 2500, end_ms: 3500, factor: 2 });
    d.camera_moves.push({
      id: "m0",
      t_ms: 1500,
      x: 0.5,
      y: 0.5,
      size: 0.3,
      easing: "smooth",
      shape: "layout",
      roundness: 0.12,
    });
    const r = remapDoc(d, fixtureMap());
    expect(r.camera_moves[0].t_ms).toBe(500);
    expect(r.trim).toEqual({ in_ms: 0, out_ms: 0 });
    expect(r.cuts).toEqual([]);
    expect(r.speed).toEqual([]);
  });

  it("rewrites clip_ms to the output duration, as edit::remap_doc does", () => {
    const r = remapDoc(base(), fixtureMap());
    expect(r.clip_ms).toBe(outDurMs(fixtureMap()));
    expect(remapDoc(base(), identityMap(60_000)).clip_ms).toBe(60_000);
  });

  it("is the identity on regions for a plain map", () => {
    const d = base();
    d.layout.push({
      id: "l0",
      start_ms: 100,
      end_ms: 900,
      layout: "camera",
      transition_ms: 350,
      easing: "smooth",
      transition_out_ms: 0,
      easing_out: "smooth",
    });
    expect(remapDoc(d, identityMap(10_000)).layout).toEqual(d.layout);
  });

  it("texts move to the output clock and clips are consumed", () => {
    const text = (id: string, start_ms: number, end_ms: number): TextItem => ({
      id,
      start_ms,
      end_ms,
      kind: "title",
      text: "x",
      style: "clean",
      pos: "bottom_center",
      offset: [0, 0],
      size: "m",
      anim_in: "fade",
      anim_out: "fade",
      in_ms: 420,
      out_ms: 420,
      easing: "smooth",
    });
    const doc = {
      ...base(),
      texts: [text("t0", 2200, 3200), text("t1", 1100, 1900)],
      clips: [{ id: "cl0", src_in_ms: 0, src_out_ms: 9000, transition_in_ms: 0 }],
    };
    const r = remapDoc(doc, fixtureMap());
    expect(r.texts.map((t) => [t.id, t.start_ms, t.end_ms])).toEqual([["t0", 700, 1350]]);
    expect(r.clips).toEqual([]);
  });
});
