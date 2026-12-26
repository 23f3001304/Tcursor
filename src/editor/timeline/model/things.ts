import type { EditOp, EffectKind, TextKind } from "../../../shared/edit";
import type { LayoutPresetName } from "../../../shared/ipc";
import { LAYOUT_NAMES } from "../../model/layoutNames";
import type { Mark } from "../../shell/glyphs/Glyph";
import { TRACK_OF, type Block, type BlockKind, type Span } from "./blocks";
import { PIECE_MS } from "./pieces";
import { fitIn, neighbours, room, rowFor } from "./place";

export type ThingId = "zoom" | TextKind | EffectKind | "layout" | "camera" | "speed" | "cut";

export interface Thing {
  id: ThingId;
  name: string;
  hint: string;
  words: string;
  mark: Mark;
  kind: Extract<BlockKind, "zoom" | "text" | "fx" | "layout" | "cam" | "speed" | "cut">;
  len: number;
  layout?: LayoutPresetName;
}
export interface Spot extends Span {
  row: number;
}

const make = (
  id: ThingId,
  name: string,
  hint: string,
  words: string,
  mark: Mark,
  kind: Thing["kind"],
  len = 4000,
): Thing => ({ id, name, hint, words, mark, kind, len });

export const THINGS: readonly Thing[] = [
  make("zoom", "Zoom", "Move closer", "magnify in", "zoom", "zoom", 3000),
  make("title", "Title", "Big words", "text heading", "text", "text"),
  make("lower_third", "Lower third", "Name and role", "text caption", "text", "text"),
  make("stat", "Big number", "One figure", "text stat percent", "text", "text"),
  make("callout", "Callout", "A short note", "text label", "text", "text"),
  make("highlight", "Highlight", "Dim around a box", "focus frame", "highlight", "fx"),
  make("spotlight", "Spotlight", "Follow the cursor", "focus dim circle", "spotlight", "fx"),
  make("blur", "Blur", "Hide something", "private password mask", "blur", "fx"),
  make("pixelate", "Pixelate", "Hide in squares", "private mask mosaic", "pixelate", "fx"),
];
export const CAMERA_THINGS: readonly Thing[] = [
  make("layout", "Layout", "Place the camera", "webcam presenter", "layout", "layout"),
  make("camera", "Camera move", "Slide your camera", "webcam keyframe", "camera", "cam", 0),
];
export const PIECES: readonly Thing[] = [
  make("speed", "Speed up", "Play a part faster", "faster", "speed", "speed", PIECE_MS),
  make("cut", "Cut a piece", "Take a part out", "remove", "cut", "cut", PIECE_MS),
];
export const layoutThing = (layout: LayoutPresetName): Thing => ({
  ...thingOf("layout"),
  name: LAYOUT_NAMES[layout],
  layout,
});
export const thingsFor = (hasWebcam: boolean): readonly Thing[] =>
  hasWebcam ? [...THINGS, ...CAMERA_THINGS] : THINGS;
export const thingOf = (id: ThingId): Thing => [...THINGS, ...CAMERA_THINGS].find((t) => t.id === id)!;

export const SHORTEST_NEW = 800;
const HEAD_START: Record<Thing["kind"], number> = {
  zoom: 500,
  text: 500,
  layout: 500,
  fx: 350,
  cam: 0,
  speed: 0,
  cut: 0,
};

export const startFor = (t: Thing, playhead: number): number => Math.max(0, playhead - HEAD_START[t.kind]);

export const probeFor = (t: Thing): Block => ({
  id: "",
  kind: t.kind,
  track: TRACK_OF[t.kind],
  s: 0,
  e: t.len,
  row: 0,
  label: t.name,
  hint: "",
  rampIn: 350,
  rampOut: 350,
});

export function spotFor(t: Thing, blocks: readonly Block[], dur: number, want: number): Spot | null {
  const at = Math.round(Math.max(0, Math.min(dur, want)));
  if (t.kind === "cam") return { s: at, e: at, row: 0 };
  const probe = probeFor(t);
  if (probe.track === "effect" || probe.kind === "layout") {
    const len = Math.min(t.len, dur);
    const s = Math.min(at, dur - len);
    return { s, e: s + len, row: rowFor(probe, blocks, { s, e: s + len }, 0) };
  }
  const mine = neighbours(probe, blocks);
  const start = mine.find((o) => at >= o.s && at < o.e)?.e ?? at;
  const len = Math.min(t.len, room({ s: start, e: start }, mine, dur).e - start);
  if (len >= SHORTEST_NEW) return { s: start, e: start + len, row: 0 };
  const s = fitIn(at, t.len, mine, dur);
  return s === null ? null : { s, e: s + t.len, row: 0 };
}

export function addOp(t: Thing, { s, e, row }: Spot): EditOp {
  const at_ms = Math.round(s);
  const dur_ms = Math.round(e - s);
  switch (t.kind) {
    case "zoom":
      return { op: "add_zoom", at_ms, dur_ms };
    case "text":
      return { op: "add_text", at_ms, dur_ms, kind: t.id as TextKind, layer: row };
    case "fx":
      return {
        op: "add_effect",
        kind: t.id as EffectKind,
        start_ms: at_ms,
        end_ms: Math.round(e),
        layer: row,
      };
    case "layout":
      return { op: "add_layout_seg", at_ms, dur_ms, layout: t.layout ?? "presenter" };
    case "speed":
      return { op: "set_speed", start_ms: at_ms, end_ms: Math.round(e), factor: 2 };
    case "cut":
      return { op: "add_cut", start_ms: at_ms, end_ms: Math.round(e) };
    case "cam":
      return { op: "add_camera_move", t_ms: at_ms, x: 0.5, y: 0.5, size: 0.25 };
  }
}
