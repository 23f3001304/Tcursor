import type { Zoom } from "../../../shared/edit";
import { presetOf, presetPatch, type MotionPreset } from "../../motion/presets";
import { ease } from "../../timeline/model/layoutTrack";
import type { PatchOf } from "../parts/item";

export type Pace = "calm" | "smooth" | "snappy";

export interface Movement {
  value: Pace;
  label: string;
  title: string;
  curve: MotionPreset["id"];
  inMs: number;
  outMs: number;
}

export const MOVEMENTS: readonly Movement[] = [
  { value: "calm", label: "Calm", title: "Slow and soft", curve: "cinematic", inMs: 900, outMs: 1100 },
  { value: "smooth", label: "Smooth", title: "The usual glide", curve: "soft", inMs: 350, outMs: 450 },
  { value: "snappy", label: "Snappy", title: "Gets there fast", curve: "snappy", inMs: 180, outMs: 220 },
];

const CLOSE = 1.7;
const near = (a: number, b: number) => a > 0 && Math.max(a / b, b / a) <= CLOSE;

export function movementOf(z: Zoom): Pace | null {
  const curve = presetOf(z.easing, z.easing_out);
  const hit = MOVEMENTS.find((m) => m.curve === curve);
  return hit && near(z.zoom_in_ms, hit.inMs) && near(z.zoom_out_ms, hit.outMs) ? hit.value : null;
}

export function movementPatch(pace: Pace): PatchOf<"update_zoom"> {
  const m = MOVEMENTS.find((x) => x.value === pace)!;
  return { ...presetPatch(m.curve), zoom_in_ms: m.inMs, zoom_out_ms: m.outMs };
}

const STEPS = 24;
const LEFT = 5;
const WIDE = 50;
const LONGEST = Math.max(...MOVEMENTS.map((m) => m.inMs));

export function movementPath(m: Movement): string {
  const { easing } = presetPatch(m.curve);
  const at = Array.from({ length: STEPS + 1 }, (_, i) => {
    const x = LEFT + (i / STEPS) * WIDE * (m.inMs / LONGEST);
    return `${x.toFixed(1)} ${(30 - ease(easing, i / STEPS) * 22).toFixed(1)}`;
  });
  return `M${at.join("L")}H${LEFT + WIDE}`;
}
