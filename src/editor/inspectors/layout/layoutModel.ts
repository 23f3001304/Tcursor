import type { Arrangement, EditOp, LayoutSeg, PanelPose } from "../../../shared/edit";
import type { LayoutPresetName, LayoutPresets } from "../../../shared/ipc";
import { LAYOUT_NAMES } from "../../model/layoutNames";
import type { GraphInput } from "../../motion/graph/graphModel";
import { arrThumb, type ArrThumb } from "../../timeline/model/arrThumb";

export function layoutGraphInput(seg: LayoutSeg, segs: readonly LayoutSeg[]): GraphInput {
  const before = segs
    .filter((s) => s.end_ms <= seg.start_ms && s.id !== seg.id)
    .sort((a, b) => b.end_ms - a.end_ms)[0];
  const after = segs
    .filter((s) => s.start_ms >= seg.end_ms && s.id !== seg.id)
    .sort((a, b) => a.start_ms - b.start_ms)[0];
  return {
    lane: "layout",
    startMs: seg.start_ms,
    endMs: seg.end_ms,
    peak: 1,
    rampIn: { easing: seg.easing, durMs: seg.transition_ms },
    rampOut: { easing: seg.easing_out, durMs: seg.transition_out_ms },
    prev: before
      ? { endMs: before.end_ms, easingOut: before.easing_out, durMs: before.transition_out_ms }
      : null,
    next: after ? { startMs: after.start_ms, easingIn: after.easing, durMs: after.transition_ms } : null,
  };
}

export type LayoutChoice = LayoutPresetName;

const DRAWN: Record<LayoutChoice, ArrThumb> = {
  screen: { screen: { x: 7, y: 7, w: 86, h: 86 }, cam: { x: 12, y: 60, w: 17, h: 30 } },
  camera: { screen: { x: 3, y: 18, w: 62, h: 64 }, cam: { x: 69, y: 28, w: 28, h: 44 } },
  presenter: { screen: { x: 30, y: 12, w: 66, h: 76 }, cam: { x: 4, y: 12, w: 24, h: 76 } },
  screen_only: { screen: { x: 7, y: 7, w: 86, h: 86 }, cam: null },
  camera_only: { screen: null, cam: { x: 7, y: 7, w: 86, h: 86 } },
};

export const LAYOUT_PRESETS = (["screen", "camera", "presenter", "screen_only", "camera_only"] as const).map(
  (value) => ({ value, label: LAYOUT_NAMES[value] }),
);

export const boxesFor = (layout: LayoutChoice, presets: LayoutPresets | null): ArrThumb =>
  presets ? arrThumb(presets[layout], 100, 100) : DRAWN[layout];

const EPS = 0.002;
const samePose = (a: PanelPose | null, b: PanelPose | null) =>
  a === null || b === null
    ? a === b
    : (["cx", "cy", "size"] as const).every((k) => Math.abs(a[k] - b[k]) < EPS);
const sameArrangement = (a: Arrangement, b: Arrangement) =>
  samePose(a.screen, b.screen) && samePose(a.cam, b.cam);

export function pickedLayout(seg: LayoutSeg, presets: LayoutPresets | null): LayoutChoice | null {
  const hit = LAYOUT_PRESETS.find((l) => l.value === seg.layout)?.value;
  if (!hit) return null;
  if (!seg.arrangement) return hit;
  return presets && sameArrangement(seg.arrangement, presets[hit].arrangement) ? hit : null;
}

export const layoutOps = (id: string, layout: LayoutChoice): EditOp[] => [
  { op: "update_layout_seg", id, layout },
  { op: "clear_arrangement", id },
];
