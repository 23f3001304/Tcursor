import { graphicOf } from "./ready";
import { placedParts } from "./read/parts";
import { ownWords } from "./read/words";
import type { Art, ArtChange, Part, Row } from "./types";

type Loose = [string, ...number[]] | string | Row;

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const wide = (r: Loose) =>
  typeof r === "string" ? 0 : Array.isArray(r) ? r.length - 1 : (r.more?.length ?? 0) + 1;
const widest = (rows: readonly Loose[]) => Math.max(0, ...rows.map(wide));

const whole = (r: Loose): Row => {
  if (typeof r === "string") return { name: r, value: 0 };
  if (!Array.isArray(r)) return { ...r, value: r.value ?? 0 };
  const [name, value = 0, ...more] = r;
  return { name, value, ...(more.length && { more }) };
};
const plain = ({ name = "", value, more = [], tone, icon, note }: Row) => [
  ...[name, value, more, tone ?? "", icon ?? "", note ?? ""],
];
const sameRows = (a: readonly Loose[], b: readonly Loose[]) =>
  same(
    a.map((r) => plain(whole(r))),
    b.map((r) => plain(whole(r))),
  );

const columnsOf = (parts: readonly Part[]) =>
  placedParts(parts).flatMap(({ part }) =>
    part.id && Array.isArray(part.chart?.columns) ? { id: part.id, columns: part.chart.columns } : [],
  );

// Another ready-made one in its place. What the person wrote themself goes along, where the other one has a
// place for it: texts by the name of their part, and tables that have enough values for it.
export function swapChange(art: Art, key: string): ArtChange | null {
  const next = graphicOf(key)?.art;
  if (!next) return null;
  const was = graphicOf(art.like ?? "")?.art;
  const usual = new Map(ownWords({ ...art, parts: was?.parts ?? [] }).map((p) => [p.id, p.text]));
  const there = new Set(ownWords({ ...art, parts: next.parts ?? [] }).map((p) => p.id));
  const parts: Exclude<ArtChange["parts"], Part[] | undefined> = {};
  for (const p of ownWords(art))
    if (there.has(p.id) && p.text !== usual.get(p.id)) parts[p.id!] = { text: p.text };

  const data: NonNullable<ArtChange["data"]> = {};
  for (const [name, rows] of Object.entries(art.data ?? {})) {
    const other = next.data?.[name] as Loose[] | undefined;
    const first = was?.data?.[name] as Loose[] | undefined;
    if (!other || (first && sameRows(first, rows)) || widest(rows) < widest(other)) continue;
    data[name] = rows;
    const [mine, theirs] = [columnsOf(art.parts)[0], columnsOf(next.parts ?? [])[0]];
    if (mine && theirs) parts[theirs.id] = { chart: { columns: mine.columns } };
  }
  const changed = !was || !same(was.behind ?? {}, art.behind ?? {});
  return {
    like: key,
    ...(art.style && { style: art.style }),
    ...(art.font && { font: art.font }),
    ...(art.hold && { hold: art.hold }),
    ...(Object.keys(art.tones ?? {}).length && { tones: art.tones }),
    ...(changed && { behind: art.behind ?? null }),
    ...(Object.keys(parts).length && { parts }),
    ...(Object.keys(data).length && { data }),
  };
}
