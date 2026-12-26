import type { EditOp, EffectRegion, MaskKind } from "../../../shared/edit";
import { DEFAULT_STRENGTH, strengthShare } from "../../model/strength";

export type CoverKind = Extract<MaskKind, "blur" | "pixelate">;

const DEFAULT_ROUNDNESS = 0.06;
const DEFAULT_FEATHER = 0.01;
const DEFAULT_RECT = [0.35, 0.4, 0.3, 0.2] as const;

export type Rect = [number, number, number, number];

export function maskLook(e: EffectRegion) {
  const cover = e.kind === "pixelate" ? "pixelate" : "blur";
  return {
    strength: strengthShare(e.strength ?? DEFAULT_STRENGTH[cover]),
    corners: Math.round((e.roundness ?? DEFAULT_ROUNDNESS) * 100),
    soft: +((e.feather ?? DEFAULT_FEATHER) * 100).toFixed(1),
    rect: [...(e.rect ?? DEFAULT_RECT)] as Rect,
  };
}

export function withSide(rect: Rect, side: 0 | 1 | 2 | 3, pct: number): Rect {
  const next = [...rect] as Rect;
  next[side] = pct / 100;
  return next;
}

export function nextEffectId(effects: readonly EffectRegion[]): number {
  const used = effects.flatMap((e) => (/^e\d+$/.test(e.id) ? [Number(e.id.slice(1))] : []));
  return used.length ? Math.max(...used) + 1 : effects.length;
}

export function coverWith(
  kind: CoverKind,
  picked: readonly EffectRegion[],
  all: readonly EffectRegion[],
): { op: EditOp; ids: string[] } {
  const from = nextEffectId(all);
  const ids = picked.map((_, i) => `e${from + i}`);
  const added = picked.map(({ start_ms, end_ms, layer }): EditOp => ({
    op: "add_effect",
    kind,
    start_ms,
    end_ms,
    layer,
  }));
  const copied = picked.map(({ rect, strength, feather, roundness, fade_in_ms, fade_out_ms }, i): EditOp => ({
    op: "update_effect",
    id: ids[i],
    fade_in_ms,
    fade_out_ms,
    ...(rect && { rect }),
    ...(typeof strength === "number" && { strength }),
    ...(typeof feather === "number" && { feather }),
    ...(typeof roundness === "number" && { roundness }),
  }));
  const gone = picked.map(({ id }): EditOp => ({ op: "remove_effect", id }));
  return { op: { op: "batch", ops: [...added, ...copied, ...gone] }, ids };
}
