import type { CamZoomAction, Zoom } from "../../../shared/edit";
import type { ZoomSettings } from "../../../hud/settings/settings";
import { fitDurations } from "../../timeline/model/layoutTrack";
import { lerpN } from "../canvas/sourceSpans";

export type CamTuple = [number, number, number, number, number, number, number, number, number];

export interface CamShown {
  cam: CamTuple;
  alpha: number;
}

export const FULL_ACTION_ROOM = 0.25;

const smoothstep = (t: number) => t * t * (3 - 2 * t);
const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);

export function zoomProgress(scale: number, targetScale: number): number {
  return clamp((scale - 1) / Math.max(targetScale - 1, 0.001), 0, 1);
}

export function resolvedCamDefault(zoom: ZoomSettings): CamZoomAction {
  if (zoom.cam_zoom_default) return zoom.cam_zoom_default;
  return zoom.camera_shrink ? { shrink: { to: zoom.camera_shrink_min } } : "stay";
}

function winnerAt(zooms: Zoom[], tMs: number): number {
  let best = -1;
  zooms.forEach((z, i) => {
    if (tMs < z.start_ms || tMs > z.end_ms) return;
    if (best < 0 || z.layer >= zooms[best].layer) best = i;
  });
  return best;
}

export function resolveCamAction(
  zooms: Zoom[],
  tMs: number,
  fallback: CamZoomAction,
  fallbackScale: number,
): [CamZoomAction, number] {
  const best = zooms[winnerAt(zooms, tMs)];
  return [best?.cam_action ?? fallback, best?.scale ?? fallbackScale];
}

export function applyCamZoomAction(
  cam: CamTuple,
  action: CamZoomAction,
  scale: number,
  targetScale: number,
): CamTuple {
  if (action === "hide" || action === "stay") return cam;
  const m = 1 + (clamp(action.shrink.to, 0.1, 1) - 1) * smoothstep(zoomProgress(scale, targetScale));
  const cx = cam[0] + cam[2] / 2,
    cy = cam[1] + cam[3] / 2;
  const w = cam[2] * m,
    h = cam[3] * m;
  return [cx - w / 2, cy - h / 2, w, h, cam[4] * m, cam[5] * m, cam[6], cam[7], cam[8]];
}

export function camZoomAlpha(action: CamZoomAction, scale: number, targetScale: number): number {
  return action === "hide" ? 1 - smoothstep(zoomProgress(scale, targetScale)) : 1;
}

function takenOver(zooms: Zoom[], tMs: number): { from: Zoom; f: number } | null {
  const now = winnerAt(zooms, tMs);
  if (now < 0) return null;
  const z = zooms[now];
  const since = zooms.reduce((at, o, i) => {
    const above = o.layer > z.layer || (o.layer === z.layer && i > now);
    return above && o.end_ms < tMs ? Math.max(at, o.end_ms + 1) : at;
  }, z.start_ms);
  const from = zooms[winnerAt(zooms, since - 1)];
  if (!from) return null;
  const [zoomIn] = fitDurations(z.zoom_in_ms, z.zoom_out_ms, Math.max(0, z.end_ms - z.start_ms));
  const zoomedBy = z.start_ms + zoomIn;
  const dur = since < zoomedBy ? zoomedBy - since : z.zoom_in_ms;
  const p = (tMs - since) / Math.max(dur, 1);
  return p < 1 ? { from, f: smoothstep(Math.max(0, p)) } : null;
}

const act = (c: CamShown, action: CamZoomAction, scale: number, targetScale: number): CamShown => ({
  cam: applyCamZoomAction(c.cam, action, scale, targetScale),
  alpha: c.alpha * camZoomAlpha(action, scale, targetScale),
});

const lerpShown = (a: CamShown, b: CamShown, f: number): CamShown => ({
  cam: a.cam.map((v, i) => lerpN(v, b.cam[i], f)) as CamTuple,
  alpha: lerpN(a.alpha, b.alpha, f),
});

export function actedCam(
  base: CamShown,
  screenW: number,
  zooms: Zoom[],
  zoom: ZoomSettings,
  tMs: number,
  scale: number,
): CamShown {
  const room = screenW / Math.max(base.cam[2], 1e-6) - 1;
  const share = clamp(room / FULL_ACTION_ROOM, 0, 1);
  const fallback = resolvedCamDefault(zoom);
  const [action, targetScale] = resolveCamAction(zooms, tMs, fallback, zoom.target_scale);
  const acted = act(base, action, scale, targetScale);
  const over = takenOver(zooms, tMs);
  if (!over) return lerpShown(base, acted, share);
  const before = act(base, over.from.cam_action ?? fallback, scale, over.from.scale);
  return lerpShown(base, lerpShown(before, acted, over.f), share);
}
