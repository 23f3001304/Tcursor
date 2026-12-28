import type { EditOp, TextSize } from "../../../shared/edit";
import { hasStrength } from "../../../shared/looks/look";
import { whole } from "../../../shared/words/words";
import { isFree } from "../../model/freeText";
import { isGraphic } from "../../model/graphic";
import type { SelectedClip } from "../../model/selected";
import { DEFAULT_STRENGTH, DIM_RANGE, hides, strengthOf, strengthShare } from "../../model/strength";

export interface MainValue {
  name: string;
  text: string;
  less: EditOp[];
  more: EditOp[];
}

export const RATES = [0.5, 1.5, 2, 4, 8];
const SIZES: TextSize[] = ["xs", "s", "m", "l", "xl"];
export const ZOOM_RANGE = [1.1, 4] as const;
const ZOOM_STEP = 0.2;
const DIM_STEP = 0.1;
const SHARE_STEP = 10;
const LOOK_STEP = 0.1;
const LETTER_STEP = 1.15;
const LETTERS = [0.02, 0.6] as const;
const WHOLES = [0.1, 4] as const;
const LOUD_STEP = 0.1;
const LOUD = [0, 2] as const;
const EPS = 1e-4;

const clamp = (v: number, [lo, hi]: readonly [number, number]) => Math.max(lo, Math.min(hi, v));
const tidy = (v: number) => Math.round(v * 1000) / 1000;

export function stepIn(list: readonly number[], v: number, by: 1 | -1): number {
  const next = by > 0 ? list.find((q) => q > v + EPS) : [...list].reverse().find((q) => q < v - EPS);
  return next ?? v;
}

export function amountOf(hit: SelectedClip, dimDefault: number): number | null {
  if (hit.kind !== "mask" && hit.kind !== "fx") return null;
  const { kind, dim, strength } = hit.effect;
  return hides(kind) ? (strength ?? DEFAULT_STRENGTH[kind]) : (dim ?? dimDefault);
}

function stepped(hit: SelectedClip, by: 1 | -1, dimDefault: number): EditOp | null {
  switch (hit.kind) {
    case "zoom": {
      const scale = tidy(clamp(hit.zoom.scale + by * ZOOM_STEP, ZOOM_RANGE));
      return { op: "update_zoom", id: hit.zoom.id, scale };
    }
    case "speed":
      return { op: "update_speed", id: hit.speed.id, factor: stepIn(RATES, hit.speed.factor, by) };
    case "text": {
      const at = SIZES.indexOf(hit.text.size) + by;
      return { op: "update_text", id: hit.text.id, size: SIZES[clamp(at, [0, SIZES.length - 1])] };
    }
    case "fx":
    case "mask": {
      const { id, kind } = hit.effect;
      const now = amountOf(hit, dimDefault)!;
      if (hides(kind)) {
        const share = Math.round((strengthShare(now) + by * SHARE_STEP) / SHARE_STEP) * SHARE_STEP;
        return { op: "update_effect", id, strength: strengthOf(clamp(share, [0, 100])) };
      }
      return { op: "update_effect", id, dim: tidy(clamp(now + by * DIM_STEP, DIM_RANGE)) };
    }
    case "sound":
    case "voice":
    case "music": {
      const gain = tidy(clamp((hit.sound.gain ?? 1) + by * LOUD_STEP, LOUD));
      return { op: "update_sound", id: hit.sound.id, gain };
    }
    case "look": {
      const { id, strength } = hit.look;
      if (isFree(hit.look)) {
        const size = tidy(clamp(whole(hit.look.words).face.size * LETTER_STEP ** by, LETTERS));
        return { op: "update_look", id, words: { face: { size } } };
      }
      if (isGraphic(hit.look)) {
        const size = tidy(clamp((hit.look.stand?.size ?? 1) * LETTER_STEP ** by, WHOLES));
        return { op: "update_look", id, stand: { size } };
      }
      return { op: "update_look", id, strength: tidy(clamp(strength + by * LOOK_STEP, [0, 1])) };
    }
    default:
      return null;
  }
}

function shownAs(hit: SelectedClip, dimDefault: number): [name: string, text: string] | null {
  switch (hit.kind) {
    case "zoom":
      return ["Zoom amount", `${hit.zoom.scale.toFixed(1)}×`];
    case "speed":
      return ["Speed", `${+hit.speed.factor.toFixed(2)}×`];
    case "text":
      return ["Text size", hit.text.size.toUpperCase()];
    case "fx":
    case "mask": {
      const v = amountOf(hit, dimDefault)!;
      const { kind } = hit.effect;
      if (hides(kind)) return ["Strength", `${strengthShare(v)}%`];
      return ["Darkness", `${Math.round(v * 100)}%`];
    }
    case "sound":
    case "voice":
    case "music":
      return ["Volume", `${Math.round((hit.sound.gain ?? 1) * 100)}%`];
    case "look":
      if (isFree(hit.look)) return ["Text size", `${Math.round(whole(hit.look.words).face.size * 100)}%`];
      if (isGraphic(hit.look)) return ["Size", `${Math.round((hit.look.stand?.size ?? 1) * 100)}%`];
      return !hasStrength(hit.look) ? null : ["Strength", `${Math.round(hit.look.strength * 100)}%`];
    default:
      return null;
  }
}

export function mainValue(hits: readonly SelectedClip[], dimDefault: number): MainValue | null {
  const shown = shownAs(hits[0], dimDefault);
  if (!shown) return null;
  const all = (by: 1 | -1) => hits.flatMap((h) => stepped(h, by, dimDefault) ?? []);
  return { name: shown[0], text: shown[1], less: all(-1), more: all(1) };
}
