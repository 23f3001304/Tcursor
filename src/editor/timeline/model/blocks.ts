import { layoutName } from "../../model/layoutNames";
import type { EditDoc } from "../../../shared/edit";
import { resolveTrim } from "../../../shared/edit";
import { isScene } from "../../../shared/math/scenes";
import { soundKind, soundName } from "../../../shared/sound/catalog";
import { heardText } from "../../../shared/sound/speech";
import { selectedClip, wordFor } from "../../model/selected";
import type { Mark } from "../../shell/glyphs/Glyph";
import { lookBlock } from "./lookBlock";
import { packRows } from "./rows";

export type TrackId =
  | "film"
  | "mic"
  | "system"
  | "sound"
  | "voice"
  | "music"
  | "zoom"
  | "caption"
  | "layout"
  | "camera"
  | "effect";
export type BlockKind =
  | "zoom"
  | "caption"
  | "layout"
  | "cam"
  | "fx"
  | "look"
  | "text"
  | "sound"
  | "voice"
  | "music"
  | "cut"
  | "speed"
  | "clip"
  | "trim";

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
  muted?: boolean;
  loud?: number;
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
  sound: "sound",
  voice: "voice",
  music: "music",
  cut: "film",
  speed: "film",
  clip: "film",
  trim: "film",
};

export const LAYERED: ReadonlySet<BlockKind> = new Set(["zoom", "fx", "look", "text", "sound", "voice"]);

export const NO_COPY: ReadonlySet<string> = new Set(["speed", "caption", "clip", "cut", "trim", "music"]);

// Many sounds last a tenth of a second. Their blocks stay wide enough to see and to take hold of.
export const leastWide = (b: Block): number => (b.kind === "sound" ? 10 : 1.5);

export const isPoint = (b: Block): boolean => b.kind === "cam";

export function seenAt(b: Block, wanted: number, now: number): number | null {
  if (b.kind === "cut" || b.kind === "trim" || (now >= b.s && now <= b.e)) return null;
  const [from, to] = [b.s + b.rampIn, b.e - b.rampOut];
  return Math.round(from < to ? Math.max(from, Math.min(to, wanted)) : (b.s + b.e) / 2);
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
  const [first, last] = doc.clips.length
    ? [Math.min(...film.map((b) => b.s)), Math.max(...film.map((b) => b.e))]
    : [trim.inMs, trim.outMs];
  const sounds = (doc.sounds ?? []).map((s) =>
    make(soundKind(s), s.id, s.whole ? first : s.start_ms, s.whole ? last : s.end_ms, {
      row: s.layer,
      label: s.speech ? heardText(s.speech) : soundName(s),
      muted: s.muted,
      loud: s.gain ?? 1,
    }),
  );
  return [
    ...film,
    ...doc.speed.map((v) => make("speed", v.id, v.start_ms, v.end_ms, { label: `${v.factor}×` })),
    ...doc.cuts.map((c) => make("cut", c.id, c.start_ms, c.end_ms)),
    ...(["sound", "voice", "music"] as const).flatMap((kind) =>
      packRows(sounds.filter((b) => b.kind === kind)),
    ),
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
