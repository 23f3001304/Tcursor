import type { Block } from "../model/blocks";
import type { Shape } from "./blocks";
import type { Paint } from "./pen";
import { toneFor } from "./tones";
import { loudest } from "./wave";

const FULL = 255;
const FAINT = 0.14;
const CLEAR = 0.46;

// The wave of an added sound across its block, as loud as it is played. It is faint up to `said`, where its
// name stands.
export function drawSound(
  { pen, view, tones }: Paint,
  b: Block,
  s: Shape,
  wave: readonly number[],
  said: number,
): void {
  const mid = s.y + s.h / 2;
  const top = (s.h / 2 - 2) * Math.min(1, b.loud ?? 1);
  const per = wave.length / s.w;
  const { glow } = toneFor(tones, "sound");
  pen.fillStyle = `rgb(${glow} / ${FAINT})`;
  const end = Math.min(view.w, s.x + s.w);
  for (let x = s.x + Math.max(0, Math.floor(-s.x / 3)) * 3; x < end; x += 3) {
    if (x >= said) pen.fillStyle = `rgb(${glow} / ${CLEAR})`;
    const at = (x - s.x) * per;
    const v = Math.max(0.75, (loudest(wave, at, at + 3 * per) / FULL) * top);
    pen.fillRect(x, mid - v, 2, v * 2);
  }
}
