import { fade, FONT, type Paint } from "./pen";
import { toneFor } from "./tones";

const SPACING = 26;
const WORD_FROM = 96;

interface Tile {
  x: number;
  y: number;
  w: number;
  h: number;
}

// A scene has no pictures of its own to show on the film track.
export function sceneTile({ pen, view, tones }: Paint, { x, y, w, h }: Tile): void {
  const tone = toneFor(tones, "look", "graphics");
  pen.fillStyle = fade(pen, y, h, [
    [0, tone.top],
    [1, tone.low],
  ]);
  pen.fillRect(x, y, w, h);
  pen.save();
  pen.globalAlpha *= 0.22;
  pen.fillStyle = tone.ink;
  const first = Math.max(0, Math.floor(-x / SPACING));
  for (let i = first; x + i * SPACING < Math.min(x + w, view.w); i++)
    for (let k = 0; k * SPACING < h; k++) {
      pen.beginPath();
      pen.arc(x + (i + 0.5) * SPACING, y + 9 + k * SPACING * 0.7, 1, 0, 7);
      pen.fill();
    }
  pen.restore();
  if (w < WORD_FROM) return;
  pen.font = `600 12px ${FONT}`;
  pen.fillStyle = tone.ink;
  const left = Math.max(x, 0);
  const middle = left + (Math.min(x + w, view.w) - left - pen.measureText("Scene").width) / 2;
  pen.fillText("Scene", middle, y + h / 2 + 0.5);
}
