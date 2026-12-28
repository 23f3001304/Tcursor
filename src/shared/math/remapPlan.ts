import { frameBounds, type Segment, type TimeMap } from "./remap";
import { sceneSegment } from "./scenes";

export interface Run {
  seg: Segment;
  kStart: number;
  kEnd: number;
  len: number;
}

export function runs(m: TimeMap, fps: number): Run[] {
  const out: Run[] = [];
  let at = 0;
  m.segments.forEach((seg, i) => {
    const b = frameBounds(m, i, fps);
    if (!b) return;
    const end = seg.outStart + (seg.clipEnd - seg.clipStart) / seg.factor;
    const until = Math.round((end * fps) / 1000);
    const len = seg.factor === 1 ? b[1] - b[0] + 1 : Math.max(1, until - at);
    at += len;
    out.push({ seg, kStart: b[0], kEnd: b[1], len });
  });
  return out;
}

export const framePlan = (m: TimeMap, fps: number): number[] =>
  runs(m, fps).flatMap(({ seg, kStart, kEnd, len }) =>
    Array.from({ length: len }, (_, j) => Math.min(kEnd, kStart + Math.floor(j * seg.factor))),
  );

export function planBoundaries(m: TimeMap, fps: number): number[] {
  const out: number[] = [];
  let lastEnd: number | undefined;
  let at = 0;
  for (const { seg, len } of runs(m, fps)) {
    if (lastEnd !== undefined && lastEnd !== seg.clipStart) out.push(at);
    lastEnd = seg.clipEnd;
    at += len;
  }
  return out;
}

export interface ClipSpan {
  clip: number;
  planStart: number;
  planLen: number;
  firstK: number;
  scene?: true;
}

export function clipSpans(m: TimeMap, fps: number): ClipSpan[] {
  const out: ClipSpan[] = [];
  let at = 0;
  for (const { seg, kStart, len } of runs(m, fps)) {
    const last = out[out.length - 1];
    if (last && last.clip === seg.clip) last.planLen += len;
    else {
      const own = { clip: seg.clip, planStart: at, planLen: len, firstK: kStart };
      out.push(sceneSegment(m, seg) ? { ...own, scene: true } : own);
    }
    at += len;
  }
  return out;
}
