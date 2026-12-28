import { layoutName } from "../../model/layoutNames";
import type { EditDoc, Look } from "../../../shared/edit";
import { resolveTrim } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { isScene } from "../../../shared/math/scenes";
import { coverOf, titleOf } from "../../../shared/looks/look";
import { firstWords, isFree, textRamps } from "../../model/freeText";
import { lookMark, selectedClip, wordFor } from "../../model/selected";
import type { Mark } from "../../shell/glyphs/Glyph";

export type TrackId = "film" | "mic" | "system" | "zoom" | "caption" | "layout" | "camera" | "effect";
export type BlockKind =
  "zoom" | "caption" | "layout" | "cam" | "fx" | "look" | "text" | "cut" | "speed" | "clip" | "trim";

export interface Span {
  s: number;
  e: number;
}

export interface Block extends Span {
  id: string;
  kind: BlockKind;
  track: TrackId;
  row: number;
  label: string;
  hint: string;
  rampIn: number;
  rampOut: number;
  mark?: Mark;
  covered?: boolean;
  scene?: boolean;
}

export const TRIM_IN = "trim-in";
export const TRIM_OUT = "trim-out";

export const TRACK_OF: Record<BlockKind, TrackId> = {
  zoom: "zoom",
  caption: "caption",
  layout: "layout",
  cam: "camera",
  fx: "effect",
  look: "effect",
  text: "effect",
  cut: "film",
  speed: "film",
  clip: "film",
  trim: "film",
};

export const LAYERED: ReadonlySet<BlockKind> = new Set(["zoom", "fx", "look", "text"]);

export const NO_COPY: ReadonlySet<string> = new Set(["speed", "caption", "clip", "cut", "trim"]);

export const isPoint = (b: Block): boolean => b.kind === "cam";

export function seenAt(b: Block, wanted: number, now: number): number | null {
  if (b.kind === "cut" || b.kind === "trim" || (now >= b.s && now <= b.e)) return null;
  const [from, to] = [b.s + b.rampIn, b.e - b.rampOut];
  return Math.round(from < to ? Math.max(from, Math.min(to, wanted)) : (b.s + b.e) / 2);
}

export function overlaps(a: Span, all: readonly Span[]): boolean {
  return all.some((o) => a.s < o.e && a.e > o.s);
}

function packRows(blocks: Block[]): Block[] {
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

// The playhead goes to a moment inside these when a look is added: a cut shows best in its middle.
export function lookRamp(key: string, len: number): number {
  const cut = entryOf(key)?.place === "cut";
  return Math.round(cut ? len * 0.45 : Math.min(900, len * 0.3));
}

function lookBlock(k: Look, all: readonly Look[]): Partial<Block> {
  const cover = coverOf(k, all);
  const ramp = lookRamp(k.look, k.end_ms - k.start_ms);
  const [rampIn, rampOut] = isFree(k) ? textRamps(k) : [ramp, ramp];
  return {
    row: k.layer,
    label: firstWords(k.words) || titleOf(k),
    mark: lookMark(k.look),
    hint: cover ? `${cover.full ? "Covered" : "Partly covered"} by ${titleOf(cover.by)}` : "",
    covered: cover?.full ?? false,
    rampIn,
    rampOut,
  };
}

export function blocksOf(doc: EditDoc, dur: number): Block[] {
  const make = (kind: BlockKind, id: string, s: number, e: number, more: Partial<Block> = {}): Block => ({
    id,
    kind,
    track: TRACK_OF[kind],
    s,
    e,
    row: 0,
    label: "",
    hint: "",
    rampIn: 0,
    rampOut: 0,
    ...more,
  });
  const trim = resolveTrim(doc.trim, dur);
  const film = doc.clips.length
    ? doc.clips.map((c, i) =>
        make("clip", c.id, c.src_in_ms, Math.min(c.src_out_ms, dur), {
          label: doc.clips.length > 1 ? `${i + 1}` : "",
          ...(isScene(doc, c) && { scene: true }),
        }),
      )
    : [make("trim", TRIM_IN, 0, trim.inMs), make("trim", TRIM_OUT, trim.outMs, dur)];
  const zooms = doc.zooms.map((z) =>
    make("zoom", z.id, z.start_ms, z.end_ms, {
      row: z.layer,
      label: `${z.scale.toFixed(1)}×`,
      hint: z.target === "cursor" ? "Follows cursor" : "Fixed point",
      rampIn: z.zoom_in_ms,
      rampOut: z.zoom_out_ms,
    }),
  );
  const effects = [
    ...doc.effects.map((f) =>
      make("fx", f.id, f.start_ms, f.end_ms, {
        row: f.layer,
        label: wordFor(selectedClip(doc, f.id)!),
        rampIn: f.fade_in_ms,
        rampOut: f.fade_out_ms,
      }),
    ),
    ...(doc.looks ?? [])
      .filter((k) => !k.whole)
      .map((k) => make("look", k.id, k.start_ms, k.end_ms, lookBlock(k, doc.looks))),
    ...(doc.texts ?? []).map((t) =>
      make("text", t.id, t.start_ms, t.end_ms, {
        row: t.layer ?? 0,
        label: t.text.split("\n")[0].trim() || wordFor({ kind: "text", text: t }),
        rampIn: t.in_ms,
        rampOut: t.out_ms,
      }),
    ),
  ];
  return [
    ...film,
    ...doc.speed.map((v) => make("speed", v.id, v.start_ms, v.end_ms, { label: `${v.factor}×` })),
    ...doc.cuts.map((c) => make("cut", c.id, c.start_ms, c.end_ms)),
    ...packRows(zooms),
    ...packRows(
      (doc.captions ?? []).map((c) => make("caption", c.id, c.start_ms, c.end_ms, { label: c.text })),
    ),
    ...packRows(
      doc.layout.map((l) =>
        make("layout", l.id, l.start_ms, l.end_ms, {
          label: layoutName(l.layout),
          rampIn: l.transition_ms,
          rampOut: l.transition_out_ms,
        }),
      ),
    ),
    ...doc.camera_moves.map((m) => make("cam", m.id, m.t_ms, m.t_ms)),
    ...packRows(effects),
  ];
}

export const hintId = (id: string): string => `hint-${id}`;

// A hint over the block it changes has nothing to say: the block keeps its own name.
export const overBlocks = (hints: readonly Block[], blocks: readonly Block[]): Block[] =>
  hints.map((h) => (blocks.some((b) => hintId(b.id) === h.id) ? { ...h, label: "" } : h));
