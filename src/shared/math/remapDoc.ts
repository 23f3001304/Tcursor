import type { Caption, EditDoc, Look } from "../edit";
import { outDurMs, outOf, type TimeMap } from "./remap";

export function outSpans(m: TimeMap, start: number, end: number): [number, number][] {
  const out: [number, number][] = [];
  for (const g of m.segments) {
    const [a, b] = [Math.max(start, g.clipStart), Math.min(end, g.clipEnd)];
    if (a >= b) continue;
    const at = (t: number) => g.outStart + (t - g.clipStart) / g.factor;
    const last = out[out.length - 1];
    if (last && last[1] === at(a)) last[1] = at(b);
    else out.push([at(a), at(b)]);
  }
  return out.map(([a, b]): [number, number] => [Math.round(a), Math.round(b)]).filter(([a, b]) => a < b);
}

// INVARIANT: every word stays in the list. A word's place in it is its place in the caption's text,
// so one that is cut out takes no time and shares the start of the next word heard.
function wordsIn(map: TimeMap, c: Caption, [from, to]: [number, number], only: boolean): Caption["words"] {
  const heard = c.words.map((w) =>
    outSpans(map, w.start_ms, w.end_ms).find(([s, e]) => only || (s < to && e > from)),
  );
  let next = heard.some(Boolean) ? to : from;
  return c.words
    .map((w, i) => ({ w, at: heard[i] }))
    .reverse()
    .map(({ w, at }) => {
      const [start_ms, end_ms] = at ?? [next, next];
      next = start_ms;
      return { ...w, start_ms, end_ms };
    })
    .reverse();
}

// INVARIANT: pieces that touch on the output clock stay one block. A cut inside a look would
// otherwise play its entrance a second time.
function looksOn(map: TimeMap, looks: readonly Look[]): Look[] {
  return looks.flatMap((k) => {
    const spans = k.whole ? [[0, outDurMs(map)]] : outSpans(map, k.start_ms, k.end_ms);
    const joined: [number, number][] = [];
    for (const [s, e] of [...spans].sort((a, b) => a[0] - b[0])) {
      const last = joined[joined.length - 1];
      if (last && s <= last[1] + 1) last[1] = Math.max(last[1], e);
      else joined.push([s, e]);
    }
    return joined.map(([start_ms, end_ms]) => ({ ...k, start_ms, end_ms }));
  });
}

export function remapDoc(doc: EditDoc, map: TimeMap): EditDoc {
  const moved = <T extends { start_ms: number; end_ms: number }>(list: T[]): T[] =>
    list.flatMap((r) =>
      outSpans(map, r.start_ms, r.end_ms).map(([start_ms, end_ms]) => ({ ...r, start_ms, end_ms })),
    );
  return {
    ...doc,
    zooms: moved(doc.zooms),
    layout: moved(doc.layout),
    effects: moved(doc.effects),
    looks: looksOn(map, doc.looks ?? []),
    texts: moved(doc.texts),
    captions: doc.captions.flatMap((c) => {
      const pieces = outSpans(map, c.start_ms, c.end_ms);
      return pieces.map((p) => ({
        ...c,
        start_ms: p[0],
        end_ms: p[1],
        words: wordsIn(map, c, p, pieces.length === 1),
      }));
    }),
    camera_moves: doc.camera_moves.map((m) => ({ ...m, t_ms: outOf(map, m.t_ms) })),
    trim: { in_ms: 0, out_ms: 0 },
    cuts: [],
    speed: [],
    clips: [],
    sounds: [],
    clip_ms: outDurMs(map),
  };
}
