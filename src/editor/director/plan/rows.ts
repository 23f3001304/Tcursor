import type { EditDoc, EditOp, Zoom } from "../../../shared/edit";
import type { AiProposal, AiProposalKind, AiRun } from "../../../shared/aiRun";
import type { Mark } from "../../shell/glyphs/Glyph";
import { clock } from "../../util/clock";
import { TRACK_OF, type Block, type BlockKind, type Span } from "../../timeline/model/blocks";
import { lengthOf } from "../../timeline/model/quiet";

export type Rect = [number, number, number, number];

export interface PlanRow {
  id: string;
  name: string;
  more: string;
  mark: Mark;
  ops: EditOp[];
  blocks: Block[];
  at: number;
  rect: Rect | null;
}

const KINDS: Record<AiProposalKind, { name: string; many: string; mark: Mark; block: BlockKind | null }> = {
  zoom: { name: "Zoom", many: "zooms", mark: "zoom", block: "zoom" },
  layout: { name: "Layout", many: "layouts", mark: "layout", block: "layout" },
  spotlight: { name: "Spotlight", many: "spotlights", mark: "spotlight", block: "fx" },
  trim: { name: "New start and end", many: "trims", mark: "cut", block: null },
  cut: { name: "Cut", many: "cuts", mark: "cut", block: "cut" },
  speed: { name: "Speed", many: "speed changes", mark: "speed", block: "speed" },
  text: { name: "Text", many: "texts", mark: "text", block: "text" },
  blur: { name: "Blur", many: "blurs", mark: "blur", block: "fx" },
  highlight: { name: "Highlight", many: "highlights", mark: "highlight", block: "fx" },
  remove: { name: "Remove", many: "removals", mark: "cut", block: null },
  change: { name: "Change", many: "changes", mark: "effects", block: null },
};
const EACH_ROW = 5;

export const hintBlock = (kind: BlockKind, id: string, { s, e }: Span, label = ""): Block => ({
  id,
  kind,
  track: TRACK_OF[kind],
  s,
  e,
  row: 0,
  label,
  hint: "",
  rampIn: 350,
  rampOut: 350,
});

function wordsOf(p: AiProposal): string {
  for (const op of p.ops) {
    if ("text" in op && typeof op.text === "string" && op.text) return op.text;
    if ("scale" in op && op.scale) return `${op.scale.toFixed(1)}×`;
    if ("factor" in op && op.factor) return `${op.factor}×`;
  }
  return KINDS[p.kind].name;
}

function blockOf(p: AiProposal): Block[] {
  const kind = KINDS[p.kind].block;
  if (!kind) return [];
  const row = p.ops.reduce((n, op) => ("layer" in op ? (op.layer ?? n) : n), 0);
  const span = { s: p.at_ms, e: p.at_ms + p.dur_ms };
  return [{ ...hintBlock(kind, `hint-${p.id}`, span, wordsOf(p)), row }];
}

const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

export function rowsOfRun({ proposals }: AiRun): PlanRow[] {
  const one = (p: AiProposal): PlanRow => ({
    id: p.id,
    name: p.kind === "trim" ? KINDS.trim.name : `${KINDS[p.kind].name} at ${clock(p.at_ms, 0)}`,
    more: p.why,
    mark: KINDS[p.kind].mark,
    ops: p.ops,
    blocks: blockOf(p),
    at: p.at_ms,
    rect: p.rect,
  });
  if (proposals.length <= EACH_ROW) return proposals.map(one);
  return [...new Set(proposals.map((p) => p.kind))].map((kind) => {
    const mine = proposals.filter((p) => p.kind === kind);
    if (mine.length === 1) return one(mine[0]);
    return {
      id: kind,
      name: `${mine.length} ${KINDS[kind].many}`,
      more: capital(mine[0].why),
      mark: KINDS[kind].mark,
      ops: mine.flatMap((p) => p.ops),
      blocks: mine.flatMap(blockOf),
      at: mine[0].at_ms,
      rect: null,
    };
  });
}

export function tidyRows(zooms: readonly Zoom[], quiet: readonly Span[]): PlanRow[] {
  const rows: PlanRow[] = [];
  if (zooms.length)
    rows.push({
      id: "zooms",
      name: `${zooms.length} zoom${zooms.length > 1 ? "s" : ""}`,
      more: "Where you click",
      mark: "zoom",
      ops: [{ op: "add_zooms", zooms: [...zooms] }],
      blocks: zooms.map((z, i) =>
        hintBlock("zoom", `hint-zoom-${i}`, { s: z.start_ms, e: z.end_ms }, `${z.scale.toFixed(1)}×`),
      ),
      at: zooms[0].start_ms,
      rect: null,
    });
  if (quiet.length)
    rows.push({
      id: "cuts",
      name: `${quiet.length} quiet part${quiet.length > 1 ? "s" : ""} cut`,
      more: `${(lengthOf(quiet) / 1000).toFixed(1)} s shorter`,
      mark: "cut",
      ops: [{ op: "add_cuts", spans: quiet.map((q): [number, number] => [q.s, q.e]) }],
      blocks: quiet.map((q, i) => hintBlock("cut", `hint-cut-${i}`, q)),
      at: quiet[0].s,
      rect: null,
    });
  return rows;
}

export const kept = (rows: readonly PlanRow[], skipped: ReadonlySet<string>): PlanRow[] =>
  rows.filter((r) => !skipped.has(r.id));

export const selectedFor = (doc: EditDoc, picks: readonly string[]): string[] =>
  picks.map((id) => (doc.captions.some((c) => c.id === id) ? `caption:${id}` : id));
