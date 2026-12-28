import type { Art, ArtChange, Part, Row } from "../types";
import { placedParts, plainName } from "./parts";

export const MAX_ROWS = 400;

export interface Table {
  key: string;
  name: string;
  rows: Row[];
  // The names of the values of a row. One without a name has an empty one, and a list of words has none.
  columns: string[];
  notes: boolean;
  icons: boolean;
  pictures: boolean;
  // The chart that shows it, with the rows it holds up and what stands behind its numbers.
  chart: { id: string; focus: string[]; after: string; named: boolean } | null;
}

const VALUE = /\bv\b/;
const COLUMN = /\bv([2-9])\b/g;

interface Use {
  charts: Part[];
  said: string;
}

// A part that names no table takes the first one, as in the engine.
function useOf(art: Art, key: string): Use {
  const first = Object.keys(art.data ?? {}).sort()[0];
  const mine = (name: string | undefined) => (name || first) === key;
  const all = placedParts(art.parts);
  const charts = all.flatMap(({ part }) => (part.chart && mine(part.chart.data) ? part : []));
  const copies = all.flatMap(({ part }) => (part.many && mine(part.many.data) ? part : []));
  return { charts, said: JSON.stringify(copies) };
}

function columnsOf({ charts, said }: Use, rows: readonly Row[]): string[] {
  const named = charts.map((p) => p.chart?.columns).find(Array.isArray) as string[] | undefined;
  if (named?.length) return named;
  const formulas = [...said.matchAll(COLUMN)].map((m) => Number(m[1]));
  const kept = Math.max(0, ...rows.map((r) => (r.more?.length ?? 0) + 1));
  const used = charts.length || VALUE.test(said) || rows.some((r) => r.value);
  const many = Math.max(used ? 1 : 0, rows.some((r) => r.more?.length) ? kept : 0, ...formulas);
  return Array.from({ length: many }, () => "");
}

function chartOf({ charts }: Use): Table["chart"] {
  const [part] = charts.filter((p) => p.id);
  if (!part) return null;
  const { focus = [], after, columns } = part.chart!;
  return {
    id: part.id!,
    focus,
    after: typeof after === "string" ? after : "",
    named: Array.isArray(columns) && columns.length > 0,
  };
}

export function tablesOf(art: Art): Table[] {
  const all = Object.entries(art.data ?? {}).filter(([, rows]) => rows.length);
  return all.flatMap(([key, rows]) => {
    const use = useOf(art, key);
    const names = !!use.charts.length || use.said.includes("{name}") || rows.some((r) => r.name);
    if (!names) return [];
    return {
      key,
      name: all.length > 1 ? plainName(key) : "Table",
      rows,
      columns: columnsOf(use, rows),
      notes: use.said.includes("{note}") || rows.some((r) => r.note),
      icons: use.said.includes('"icon":"row"') || rows.some((r) => r.icon),
      pictures: use.said.includes('"asset":"row"'),
      chart: chartOf(use),
    };
  });
}

export const cellOf = (r: Row, at: number): number => (at === 0 ? r.value : (r.more?.[at - 1] ?? 0));

export function withCell(r: Row, at: number, v: number): Row {
  if (at === 0) return { ...r, value: v };
  const more = Array.from({ length: Math.max(at, r.more?.length ?? 0) }, (_, i) => r.more?.[i] ?? 0);
  more[at - 1] = v;
  return { ...r, more };
}

export function moved<T>(all: readonly T[], from: number, to: number): T[] {
  const rest = all.filter((_, i) => i !== from);
  return [...rest.slice(0, to), all[from], ...rest.slice(to)];
}

export const newRow = ({ rows, columns, icons, pictures }: Table): Row => ({
  name: `New ${rows.length + 1}`,
  value: columns.length ? (rows[rows.length - 1]?.value ?? 1) : 0,
  ...(columns.length > 1 && { more: columns.slice(1).map((_, i) => rows[rows.length - 1]?.more?.[i] ?? 0) }),
  ...(icons && { icon: rows[rows.length - 1]?.icon ?? "star" }),
  ...(pictures && { asset: rows[rows.length - 1]?.asset }),
});

type Charted = { focus?: string[]; after?: string; columns?: string[] };

export function tableChange({ key, chart }: Table, rows: Row[] | null, shown?: Charted): ArtChange {
  return {
    ...(rows && { data: { [key]: rows } }),
    ...(shown && chart && { parts: { [chart.id]: { chart: shown } } }),
  };
}

// A row that the chart holds up keeps its place there under its new name.
export function renamed(t: Table, rows: readonly Row[], at: number, name: string): ArtChange {
  const was = rows[at].name ?? "";
  const next = rows.map((r, i) => (i === at ? { ...r, name } : r));
  const held = t.chart?.focus.includes(was);
  return tableChange(
    t,
    next,
    held ? { focus: t.chart!.focus.map((f) => (f === was ? name : f)) } : undefined,
  );
}
