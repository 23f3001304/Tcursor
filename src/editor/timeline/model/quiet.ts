import type { Span } from "./blocks";

const KEEP_AROUND_CLICK = 500;
const SHORTEST = 1000;

export function quietAround(spans: readonly [number, number][], clicks: readonly number[]): Span[] {
  return spans.flatMap(([from, to]) => {
    const out: Span[] = [];
    let s = from;
    for (const c of [...clicks.filter((q) => q > from && q < to), Infinity]) {
      const e = Math.min(to, c - KEEP_AROUND_CLICK);
      if (e - s >= SHORTEST) out.push({ s: Math.round(s), e: Math.round(e) });
      s = c + KEEP_AROUND_CLICK;
    }
    return out;
  });
}

export const notCutYet = (
  quiet: readonly Span[],
  cuts: readonly { start_ms: number; end_ms: number }[],
): Span[] => quiet.filter((q) => !cuts.some((c) => c.start_ms < q.e && c.end_ms > q.s));

export const lengthOf = (spans: readonly Span[]): number => spans.reduce((n, q) => n + q.e - q.s, 0);
