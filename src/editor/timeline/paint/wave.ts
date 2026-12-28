import type { AudioPeaks } from "../../../shared/ipc";
import { fade, roundBox, spot, type Paint } from "./pen";

export interface WaveLook {
  sound: AudioPeaks | null;
  gain: number;
  playhead: number;
  playing: boolean;
}

export function loudest(peaks: readonly number[], from: number, to: number): number {
  if (to - from < 1) {
    const i = Math.floor(from);
    const g = from - i;
    return (peaks[i] ?? 0) * (1 - g) + (peaks[i + 1] ?? 0) * g;
  }
  let m = 0;
  for (let i = Math.max(0, Math.floor(from)); i < to; i++) m = Math.max(m, peaks[i] ?? 0);
  return m;
}

export function drawWave(p: Paint, id: "mic" | "system", look: WaveLook): void {
  const at = spot(p, id);
  const { pen, view, tones } = p;
  if (!at || at.y > view.h || at.y + at.h < 0) return;
  const mid = at.y + at.h / 2;
  const top = at.h / 2 - 2;
  const left = Math.max(0, view.x(0));
  const end = Math.min(view.w, view.x(p.filmed));
  pen.save();
  roundBox(pen, view.x(0), at.y, p.filmed * view.scale, at.h, 7);
  pen.clip();
  pen.fillStyle = tones.wave.back;
  pen.fillRect(0, at.y, view.w, at.h);
  if (!look.gain) pen.globalAlpha = 0.4;
  const paint = ([edge, core]: [string, string]) =>
    fade(pen, mid - top, top * 2, [
      [0, edge],
      [0.5, core],
      [1, edge],
    ]);
  const dim = paint(tones.wave.dim);
  const lit = paint(tones.wave.lit);
  const px = view.x(look.playhead);
  const per = (look.sound?.per_sec ?? 0) / 1000;
  for (let x = Math.floor(left / 3) * 3; x < end; x += 3) {
    const m = look.sound ? loudest(look.sound.peaks, view.t(x) * per, view.t(x + 3) * per) : 0;
    const near = look.playing ? 1 + 0.35 * Math.exp(-(((x - px) / 34) ** 2)) : 1;
    const v = Math.max(0.75, Math.min(top, m * top * near * (look.gain || 1)));
    pen.fillStyle = x < px ? lit : dim;
    pen.fillRect(x, mid - v, 2, v * 2);
  }
  pen.restore();
}
