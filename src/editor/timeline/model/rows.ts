import type { Block, Span } from "./blocks";

export function overlaps(a: Span, all: readonly Span[]): boolean {
  return all.some((o) => a.s < o.e && a.e > o.s);
}

export function packRows(blocks: Block[]): Block[] {
  const rows: Span[][] = [];
  return [...blocks]
    .sort((a, b) => a.s - b.s || b.e - a.e)
    .map((b) => {
      let row = b.row;
      while (overlaps(b, (rows[row] ??= []))) row++;
      rows[row].push(b);
      return row === b.row ? b : { ...b, row };
    });
}

export function restack(blocks: readonly Block[]): Block[] {
  const rows = packRows(blocks.filter((b) => b.kind === "layout").map((b) => ({ ...b, row: 0 })));
  const by = new Map(rows.map((b) => [b.id, b]));
  return blocks.map((b) => by.get(b.id) ?? b);
}
