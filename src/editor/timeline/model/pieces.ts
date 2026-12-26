import type { Block, Span } from "./blocks";

export const PIECE_MS = 4000;
const SHORTEST = 400;

export function pieceAt(
  kind: "cut" | "speed",
  blocks: readonly Block[],
  at: number,
  dur: number,
): Span | string | null {
  const mine = blocks.filter((b) => b.kind === kind);
  const had = mine.find((b) => at >= b.s && at < b.e);
  if (had) return had.id;
  const from = mine.reduce((m, b) => (b.e <= at ? Math.max(m, b.e) : m), 0);
  const to = mine.reduce((m, b) => (b.s > at ? Math.min(m, b.s) : m), dur);
  const e = Math.min(to, at + PIECE_MS);
  const s = e - at >= SHORTEST ? at : Math.max(from, e - PIECE_MS);
  return e - s >= SHORTEST ? { s: Math.round(s), e: Math.round(e) } : null;
}
