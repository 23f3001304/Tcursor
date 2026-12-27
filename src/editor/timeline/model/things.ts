import { GRAPHIC } from "../../../shared/art/ready";
import type { ArtChange } from "../../../shared/art/types";
import type { EditOp, EffectKind, Rect4 } from "../../../shared/edit";
import type { LayoutPresetName } from "../../../shared/ipc";
import type { MadeChange } from "../../../shared/made/types";
import { FIRST_TEXT } from "../../../shared/words/recipes";
import { FREE_TEXT } from "../../../shared/words/words";
import { LAYOUT_NAMES } from "../../model/layoutNames";
import type { Mark } from "../../shell/glyphs/Glyph";
import { TRACK_OF, type Block, type BlockKind, type Span } from "./blocks";
import { PIECE_MS } from "./pieces";
import { fitIn, neighbours, room, rowFor } from "./place";

export type ThingId = "zoom" | "text" | EffectKind | "layout" | "camera" | "speed" | "cut" | "look" | "mix";

// An effect of its own: a ready-made one, or one the person kept. `still` names the picture of it.
export interface MadeThing {
  id: string;
  kept: boolean;
  say: string;
  still?: string;
  change: MadeChange;
}

export interface Thing {
  id: ThingId;
  name: string;
  hint: string;
  words: string;
  mark: Mark;
  kind: Extract<BlockKind, "zoom" | "fx" | "look" | "layout" | "cam" | "speed" | "cut">;
  len: number;
  layout?: LayoutPresetName;
  look?: string;
  like?: string;
  made?: MadeThing;
  // A graphic: `like` is the ready-made one or the asset that it begins with.
  art?: ArtChange;
  // A file with its picture, if there is one. Others are drawn by the engine.
  pic?: string;
  rect?: Rect4;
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
  {
    ...make(
      "text",
      "Text",
      "Words your way",
      "title heading type letters lower third callout caption",
      "text",
      "look",
    ),
    len: Math.round(FIRST_TEXT.secs * 1000),
    look: FREE_TEXT,
    like: FIRST_TEXT.key,
  },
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
  layout: 500,
  fx: 350,
  look: 0,
  cam: 0,
  speed: 0,
  cut: 0,
};

export const startFor = (t: Thing, playhead: number): number => Math.max(0, playhead - HEAD_START[t.kind]);

export const keyOf = (t: Thing): string =>
  t.look && t.id !== "text"
    ? [t.id, t.look, t.like, t.made?.id, t.art?.like].filter(Boolean).join("-")
    : t.id;

export const probeFor = (t: Thing): Block => ({
  id: "",
  kind: t.kind,
  track: TRACK_OF[t.kind],
  s: 0,
  e: t.len,
  row: 0,
  label: t.name,
  hint: "",
  mark: t.look === GRAPHIC ? "graphics" : undefined,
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
    case "fx":
      return {
        op: "add_effect",
        kind: t.id as EffectKind,
        start_ms: at_ms,
        end_ms: Math.round(e),
        layer: row,
      };
    case "look": {
      const span = { start_ms: at_ms, end_ms: Math.round(e) };
      if (t.id === "mix") return { op: "add_mix", mix: t.look!, ...span };
      const more = {
        ...(t.rect && { rect: t.rect }),
        ...(t.like && { words: { like: t.like } }),
        ...(t.made && { made: t.made.change }),
        ...(t.art && { art: t.art }),
      };
      return { op: "add_look", look: t.look!, ...span, layer: row, ...more };
    }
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
