import type { Block } from "../model/blocks";
import { FONT, roundBox, type Paint } from "./pen";

interface Shape {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
}

function hatch({ pen, view }: Paint, s: Shape, colour: string, chevrons: boolean): void {
  const from = Math.max(s.x, -20);
  const to = Math.min(s.x + s.w, view.w + 20);
  pen.beginPath();
  pen.lineWidth = 1.5;
  pen.strokeStyle = colour;
  if (chevrons)
    for (let x = s.x + 6 + Math.max(0, Math.floor((from - s.x) / 14)) * 14; x < to; x += 14) {
      pen.moveTo(x, s.y + s.h - 14);
      pen.lineTo(x + 5, s.y + s.h - 9);
      pen.lineTo(x, s.y + s.h - 4);
    }
  else
    for (let x = from - s.h - ((from - s.h - view.x(0)) % 8); x < to; x += 8) {
      pen.moveTo(x, s.y + s.h);
      pen.lineTo(x + s.h, s.y);
    }
  pen.stroke();
}

export function drawPatch(p: Paint, b: Block, s: Shape, bright: number): void {
  const { pen, view, tones } = p;
  const cut = b.kind !== "speed";
  const { patch } = tones;
  roundBox(pen, s.x, s.y, s.w, s.h, s.r);
  pen.save();
  pen.clip();
  pen.fillStyle = cut ? patch.cut : patch.speed;
  pen.fillRect(s.x, s.y, s.w, s.h);
  if (bright > 0.01) {
    pen.fillStyle = `rgb(255 255 255 / ${0.09 * bright})`;
    pen.fillRect(s.x, s.y, s.w, s.h);
  }
  hatch(p, s, cut ? patch.cutHatch : patch.speedHatch, !cut);
  const secs = (b.e - b.s) / 1000;
  const text = !cut
    ? b.label
    : b.kind === "trim"
      ? "Left out"
      : s.w > 74
        ? `Cut ${secs.toFixed(1)} s`
        : `${secs.toFixed(0)} s`;
  if (s.w > 34) {
    pen.font = `560 12px ${FONT}`;
    pen.fillStyle = cut ? patch.cutInk : patch.speedInk;
    const tw = pen.measureText(text).width;
    const left = Math.max(s.x, 0);
    const right = Math.min(s.x + s.w, view.w);
    if (right - left > tw + 8) pen.fillText(text, (left + right) / 2 - tw / 2, s.y + s.h / 2 + 0.5);
  }
  pen.restore();
}
