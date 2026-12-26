import { describe, expect, it } from "vitest";
import { buildTimeMap, outOf } from "./remap";
import { emptyDoc as base, fixtureMap, spot } from "./remap.fixture";
import { outSpans, remapDoc } from "./remapDoc";

const clip = (id: string, src_in_ms: number, src_out_ms: number) => ({
  id,
  src_in_ms,
  src_out_ms,
  transition_in_ms: 0,
});

describe("outSpans (Rust TimeMap::out_spans)", () => {
  it("lands in one piece between its two ends while no clip has moved", () => {
    const m = fixtureMap();
    for (let s = 0; s < 10_000; s += 170)
      for (let e = s + 10; e <= 10_000; e += 230) {
        const [a, b] = [outOf(m, s), outOf(m, e)];
        expect(outSpans(m, s, e), `${s}..${e}`).toEqual(a < b ? [[a, b]] : []);
      }
  });

  it("shows wherever its moments play when a clip has moved", () => {
    const clips = [clip("cl1", 6000, 9000), clip("cl0", 500, 6000)];
    const m = buildTimeMap({ in_ms: 500, out_ms: 9000 }, [], [], clips, 10_000);
    expect(outSpans(m, 6000, 9000)).toEqual([[0, 3000]]);
    expect(outSpans(m, 500, 9000)).toEqual([[0, 8500]]);
    expect(outSpans(m, 5000, 7000)).toEqual([
      [0, 1000],
      [7500, 8500],
    ]);
    expect(outSpans(m, 0, 500)).toEqual([]);
  });
});

describe("remapDoc over moved clips (Rust remap_doc_tests)", () => {
  it("keeps a block on its own moments when the clips change places", () => {
    const d = base();
    d.effects = [
      spot("ends_at_the_join", 4000, 6000),
      spot("ends_at_the_end", 8000, 10_000),
      spot("across_the_join", 5000, 7000),
      spot("whole", 0, 10_000),
    ];
    const clips = [clip("cl1", 6000, 10_000), clip("cl0", 0, 6000)];
    const r = remapDoc(d, buildTimeMap({ in_ms: 0, out_ms: 0 }, [], [], clips, 10_000));
    expect(r.effects.map((e) => [e.id, e.start_ms, e.end_ms])).toEqual([
      ["ends_at_the_join", 8000, 10_000],
      ["ends_at_the_end", 2000, 4000],
      ["across_the_join", 0, 1000],
      ["across_the_join", 9000, 10_000],
      ["whole", 0, 10_000],
    ]);
  });

  it("leaves the other words lined up with the text when one is cut out of a caption", () => {
    const d = base();
    const word = (start_ms: number, end_ms: number, text: string) => ({ start_ms, end_ms, text });
    d.captions.push({
      id: "c0",
      start_ms: 1000,
      end_ms: 3000,
      text: "hello there world",
      words: [word(1200, 1800, "hello"), word(2000, 2400, "there"), word(2400, 3000, "world")],
    });
    const [c] = remapDoc(d, fixtureMap()).captions;
    expect(c.words.map((w) => w.text)).toEqual(["hello", "there", "world"]);
    expect(c.words.filter((w) => w.start_ms <= c.start_ms).length - 1).toBe(1);
  });

  it("gives each piece of a caption the words that are heard in it", () => {
    const d = base();
    const word = (start_ms: number, end_ms: number, text: string) => ({ start_ms, end_ms, text });
    d.captions.push({
      id: "c0",
      start_ms: 5000,
      end_ms: 7000,
      text: "one two",
      words: [word(5200, 5800, "one"), word(6200, 6800, "two")],
    });
    const clips = [clip("cl1", 6000, 10_000), clip("cl0", 0, 6000)];
    const r = remapDoc(d, buildTimeMap({ in_ms: 0, out_ms: 0 }, [], [], clips, 10_000));
    expect(r.captions.map((c) => c.words.map((w) => [w.text, w.start_ms, w.end_ms]))).toEqual([
      [
        ["one", 200, 200],
        ["two", 200, 800],
      ],
      [
        ["one", 9200, 9800],
        ["two", 10_000, 10_000],
      ],
    ]);
  });
});
