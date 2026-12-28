import type {
  CameraMove,
  Caption,
  Clip,
  Cut,
  EditDoc,
  EffectRegion,
  LayoutSeg,
  Look,
  SoundItem,
  Speed,
  TextItem,
  Zoom,
} from "../../shared/edit";
import { GRAPHIC } from "../../shared/art/ready";
import { isMask } from "../../shared/edit";
import { entryOf } from "../../shared/looks/catalog";
import { titleOf } from "../../shared/looks/look";
import { isScene } from "../../shared/math/scenes";
import { soundKind, soundName, type SoundKind } from "../../shared/sound/catalog";
import type { Mark } from "../shell/glyphs/Glyph";
import { isFree } from "./freeText";

export type SelectedClip =
  | { kind: "zoom"; zoom: Zoom }
  | { kind: "fx"; effect: EffectRegion }
  | { kind: "mask"; effect: EffectRegion }
  | { kind: "look"; look: Look }
  | { kind: "layout"; layout: LayoutSeg }
  | { kind: "cam"; move: CameraMove }
  | { kind: "cut"; cut: Cut }
  | { kind: "speed"; speed: Speed }
  | { kind: "caption"; caption: Caption }
  | { kind: "text"; text: TextItem }
  | { kind: SoundKind; sound: SoundItem }
  | { kind: "clip"; clip: Clip; scene?: true };

export type SelectedKind = SelectedClip["kind"];

export function selectedClip(doc: EditDoc, sel: string | null): SelectedClip | null {
  if (!sel) return null;
  const byId = (x: { id: string }) => x.id === sel;
  const zoom = doc.zooms.find(byId);
  if (zoom) return { kind: "zoom", zoom };
  const effect = doc.effects.find(byId);
  if (effect) return isMask(effect) ? { kind: "mask", effect } : { kind: "fx", effect };
  const look = doc.looks?.find(byId);
  if (look) return { kind: "look", look };
  const layout = doc.layout.find(byId);
  if (layout) return { kind: "layout", layout };
  const move = doc.camera_moves.find(byId);
  if (move) return { kind: "cam", move };
  const cut = doc.cuts.find(byId);
  if (cut) return { kind: "cut", cut };
  const speed = doc.speed.find(byId);
  if (speed) return { kind: "speed", speed };
  const caption = doc.captions?.find(byId);
  if (caption) return { kind: "caption", caption };
  const text = doc.texts?.find(byId);
  if (text) return { kind: "text", text };
  const sound = doc.sounds?.find(byId);
  if (sound) return { kind: soundKind(sound), sound };
  const clip = doc.clips.find(byId);
  if (clip) return { kind: "clip", clip, ...(isScene(doc, clip) && { scene: true }) };
  return null;
}

const TEXT_WORD = {
  title: "Title",
  lower_third: "Lower third",
  stat: "Big number",
  callout: "Callout",
} as const;
const MASK_WORD = {
  spotlight: "Spotlight",
  blur: "Blur",
  pixelate: "Pixelate",
  highlight: "Highlight",
} as const;

export function wordFor(hit: SelectedClip): string {
  switch (hit.kind) {
    case "zoom":
      return "Zoom";
    case "fx":
    case "mask":
      return MASK_WORD[hit.effect.kind];
    case "look":
      return titleOf(hit.look);
    case "layout":
      return "Layout";
    case "cam":
      return "Camera move";
    case "cut":
      return "Cut";
    case "speed":
      return "Speed";
    case "caption":
      return "Caption";
    case "text":
      return TEXT_WORD[hit.text.kind];
    case "sound":
    case "voice":
    case "music":
      return soundName(hit.sound);
    case "clip":
      return hit.scene ? "Scene" : "Clip";
  }
}

const MARK_OF: Record<Exclude<SelectedKind, "fx" | "mask" | "look">, Mark> = {
  zoom: "zoom",
  layout: "layout",
  cam: "camera",
  cut: "cut",
  speed: "speed",
  caption: "captions",
  text: "text",
  sound: "sound",
  voice: "voice",
  music: "music",
  clip: "recording",
};
export const lookMark = (key: string): Mark =>
  key === GRAPHIC ? "graphics" : (entryOf(key)?.group ?? "effects");
export function markFor(hit: SelectedClip): Mark {
  if (hit.kind === "look") return lookMark(hit.look.look);
  if (hit.kind === "clip" && hit.scene) return "graphics";
  return hit.kind === "fx" || hit.kind === "mask" ? hit.effect.kind : MARK_OF[hit.kind];
}

export function spanFor(hit: SelectedClip): [number, number] | null {
  switch (hit.kind) {
    case "zoom":
      return [hit.zoom.start_ms, hit.zoom.end_ms];
    case "fx":
    case "mask":
      return [hit.effect.start_ms, hit.effect.end_ms];
    case "look":
      return hit.look.whole ? null : [hit.look.start_ms, hit.look.end_ms];
    case "layout":
      return [hit.layout.start_ms, hit.layout.end_ms];
    case "cut":
      return [hit.cut.start_ms, hit.cut.end_ms];
    case "speed":
      return [hit.speed.start_ms, hit.speed.end_ms];
    case "caption":
      return [hit.caption.start_ms, hit.caption.end_ms];
    case "text":
      return [hit.text.start_ms, hit.text.end_ms];
    case "sound":
    case "voice":
    case "music":
      return hit.sound.whole ? null : [hit.sound.start_ms, hit.sound.end_ms];
    case "clip":
      return [hit.clip.src_in_ms, hit.clip.src_out_ms];
    case "cam":
      return null;
  }
}

export interface Picked {
  hits: SelectedClip[];
  first: SelectedClip;
  same: boolean;
  label: string;
  mark: Mark;
}

const lookNoun = (k: Look): string => (isFree(k) ? "text" : k.look === GRAPHIC ? "graphic" : "effect");

export const nounOf = ({ first, same, hits, label }: Picked): string =>
  same && first.kind === "look"
    ? `${lookNoun(first.look)}${hits.length > 1 ? "s" : ""}`
    : label.toLowerCase();

export function pickedOf(doc: EditDoc, picks: readonly string[]): Picked | null {
  const hits = picks.flatMap((id) => selectedClip(doc, id) ?? []);
  if (!hits.length) return null;
  const first = hits[0];
  const word = wordFor(first);
  const same = hits.every((h) => h.kind === first.kind && wordFor(h) === word);
  const label = !same
    ? `${hits.length} things`
    : hits.length > 1
      ? first.kind === "look" && !isFree(first.look)
        ? `${word} × ${hits.length}`
        : `${hits.length} ${word.toLowerCase()}s`
      : word;
  return { hits, first, same, label, mark: markFor(first) };
}
