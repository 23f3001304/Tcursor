import type { Settings } from "../hud/settings/settings";

export type ZoomTarget = "cursor" | { fixed: { x: number; y: number } };

export type { CamZoomAction } from "../hud/settings/settings";
export type { CopyAt, EditOp } from "./editOps";
export type { TextAnchor, TextAnim, TextItem, TextKind, TextSize } from "./editText";
export { TEXT_SIZE_FRACS } from "./editText";
export type { Clip } from "./editClips";
export type { Look, LookChange, LookValue, Rect4 } from "./looks/types";
export type { FilmObject, ObjectChange, Only } from "./objects/types";
export type { SoundItem } from "./sound/types";
import type { TextItem } from "./editText";
import type { Clip } from "./editClips";
import type { Look } from "./looks/types";
import type { FilmObject } from "./objects/types";
import type { SoundItem } from "./sound/types";
import type { CamZoomAction } from "../hud/settings/settings";

export interface Zoom {
  id: string;
  start_ms: number;
  end_ms: number;
  target: ZoomTarget;
  scale: number;
  easing: string;
  zoom_in_ms: number;
  zoom_out_ms: number;
  layer: number;
  cam_action?: CamZoomAction | null;
  smart_typing?: boolean;
  easing_out?: string | null;
}

export interface Cut {
  id: string;
  start_ms: number;
  end_ms: number;
}
export interface Speed {
  id: string;
  start_ms: number;
  end_ms: number;
  factor: number;
}

export interface PanelPose {
  cx: number;
  cy: number;
  size: number;
}

export interface Arrangement {
  screen: PanelPose | null;
  cam: PanelPose | null;
}

export interface LayoutSeg {
  id: string;
  start_ms: number;
  end_ms: number;
  layout: string;
  transition_ms: number;
  easing: string;
  transition_out_ms: number;
  easing_out: string;
  arrangement?: Arrangement | null;
}
export interface Trim {
  in_ms: number;
  out_ms: number;
}

export type Aspect = "source" | "wide_16x9" | "vertical_9x16" | "square_1x1" | "classic_4x3";

export function resolveTrim(trim: Trim, durMs: number): { inMs: number; outMs: number } {
  const outMs = trim.out_ms === 0 ? durMs : Math.min(trim.out_ms, durMs);
  const inMs = Math.min(trim.in_ms, outMs);
  return { inMs, outMs };
}

export type EffectKind = "spotlight" | "blur" | "pixelate" | "highlight";
export const MASK_KINDS = ["blur", "pixelate", "highlight"] as const;
export type MaskKind = (typeof MASK_KINDS)[number];
export const isMask = (e: EffectRegion): boolean => e.kind !== "spotlight";
export interface EffectRegion {
  id: string;
  kind: EffectKind;
  start_ms: number;
  end_ms: number;
  fade_in_ms: number;
  fade_out_ms: number;
  mode?: string;
  dim?: number;
  radius?: number;
  feather?: number;
  layer: number;
  rect?: [number, number, number, number];
  strength?: number;
  roundness?: number;
  // A spotlight that stays on this object, wherever the pointer is.
  object?: string;
}

export interface CaptionWord {
  start_ms: number;
  end_ms: number;
  text: string;
}

export interface Caption {
  id: string;
  start_ms: number;
  end_ms: number;
  text: string;
  words: CaptionWord[];
}

export type CamMoveShape = "layout" | "circle" | "rounded" | "rect";
export interface CameraMove {
  id: string;
  t_ms: number;
  x: number;
  y: number;
  size: number;
  easing: string;
  shape: CamMoveShape;
  roundness: number;
}

export interface EditDoc {
  version: number;
  trim: Trim;
  cuts: Cut[];
  zooms: Zoom[];
  speed: Speed[];
  layout: LayoutSeg[];
  effects: EffectRegion[];
  looks: Look[];
  objects?: FilmObject[];
  sounds?: SoundItem[];
  camera_moves: CameraMove[];
  aspect: Aspect;
  settings: Settings;
  captions: Caption[];
  texts: TextItem[];
  clips: Clip[];
  clip_ms: number;
}
