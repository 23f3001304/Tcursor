import { clock } from "../../util/clock";
import type { Span } from "../model/blocks";
import { ROW_GAP, RULER } from "../model/tracks";
import { FONT, roundBox, spot, type Paint } from "./pen";
import { TAIL } from "../engine/view/viewport";

const STEPS = [500, 1000, 2000, 5000, 10_000, 15_000, 30_000, 60_000, 120_000, 300_000, 600_000];
const LABEL_ROOM = 76;
const INK_IN = 8;

export const rulerStep = (scale: number): number =>
  STEPS.find((s) => s * scale > LABEL_ROOM) ?? STEPS[STEPS.length - 1];

export function drawBeds(p: Paint, effectRows: number): void {
  const { pen, view, tones } = p;
  const left = Math.max(0, view.x(0));
  const right = Math.min(view.w, view.x(view.dur));
  for (const t of p.tracks.all) {
    for (let i = 0; i < t.rows; i++) {
      const h = t.rowH;
      const y = t.y + RULER - view.y + i * (h + ROW_GAP);
      if (y > view.h || y + h < RULER) continue;
      pen.fillStyle = t.id === "effect" && i >= effectRows ? tones.bedNew : tones.bed;
      roundBox(pen, left, y, right - left, h, 7);
      pen.fill();
    }
  }
}

export function drawRuler(p: Paint): void {
  const { pen, view, tones } = p;
  const step = rulerStep(view.scale);
  const sub = step / 5;
  pen.font = `420 12px ${FONT}`;
  const last = Math.min(view.dur, view.t(view.w));
  for (let i = Math.max(0, Math.ceil(view.at / sub)); i * sub <= last; i++) {
    const x = Math.round(view.x(i * sub)) + 0.5;
    const big = i % 5 === 0;
    pen.strokeStyle = big ? tones.ruler.big : tones.ruler.small;
    pen.lineWidth = 1;
    pen.beginPath();
    pen.moveTo(x, RULER - (big ? 9 : 5));
    pen.lineTo(x, RULER - 1);
    pen.stroke();
    if (!big) continue;
    const text = clock(i * sub, step < 1000 ? 1 : 0);
    if (x + INK_IN + pen.measureText(text).width > view.w - TAIL) continue;
    pen.fillStyle = tones.ruler.ink;
    pen.fillText(text, x + INK_IN, 11);
  }
}

export function drawLine({ pen, view }: Paint, t: number, colour: string, w: number): void {
  pen.fillStyle = colour;
  pen.fillRect(Math.round(view.x(t)) - w / 2, RULER - 2, w, view.h);
}

export function drawPlayhead(p: Paint, t: number): void {
  const { pen, view, tones } = p;
  const x = Math.round(view.x(t));
  if (x < -8 || x > view.w + 8) return;
  drawLine(p, t, `rgb(${tones.headGlow} / .16)`, 9);
  drawLine(p, t, tones.head, 1.5);
  pen.save();
  pen.shadowColor = `rgb(${tones.headGlow} / .7)`;
  pen.shadowBlur = 9;
  pen.fillStyle = tones.head;
  pen.beginPath();
  pen.moveTo(x - 5.5, 15);
  pen.arcTo(x - 5.5, 13, x, 13, 2);
  pen.arcTo(x + 5.5, 13, x + 5.5, 20, 2);
  pen.lineTo(x + 5.5, 21);
  pen.lineTo(x, 27);
  pen.lineTo(x - 5.5, 21);
  pen.closePath();
  pen.fill();
  pen.restore();
}

export function drawGhost(p: Paint, span: Span): void {
  const at = spot(p, "zoom");
  if (!at) return;
  const { pen, view, tones } = p;
  const x = view.x(span.s);
  const w = (span.e - span.s) * view.scale - 1;
  pen.fillStyle = tones.ghost.fill;
  pen.strokeStyle = tones.ghost.line;
  pen.lineWidth = 1;
  roundBox(pen, x + 0.5, at.y + 1.5, w - 1, at.h - 3, 6);
  pen.fill();
  pen.stroke();
  const cx = x + w / 2;
  const cy = at.y + at.h / 2;
  pen.strokeStyle = tones.ghost.ink;
  pen.lineWidth = 1.5;
  pen.beginPath();
  pen.moveTo(cx - 4, cy);
  pen.lineTo(cx + 4, cy);
  pen.moveTo(cx, cy - 4);
  pen.lineTo(cx, cy + 4);
  pen.stroke();
}

export function drawMarquee({ pen, tones }: Paint, x0: number, y0: number, x1: number, y1: number): void {
  const box = [Math.min(x0, x1), Math.min(y0, y1), Math.abs(x1 - x0), Math.abs(y1 - y0)] as const;
  pen.fillStyle = tones.marquee.fill;
  pen.fillRect(...box);
  pen.strokeStyle = tones.marquee.line;
  pen.lineWidth = 1;
  pen.strokeRect(box[0] + 0.5, box[1] + 0.5, box[2], box[3]);
}

export const SWEEP_MS = 900;

export function drawSweep({ pen, view, tones, now }: Paint, from: number): void {
  const x = ((now - from) / SWEEP_MS) * view.w;
  const g = pen.createLinearGradient(x - 260, 0, x + 24, 0);
  g.addColorStop(0, tones.sweep[0]);
  g.addColorStop(0.86, tones.sweep[1]);
  g.addColorStop(1, tones.sweep[2]);
  pen.save();
  pen.globalCompositeOperation = tones.sweepBlend;
  pen.fillStyle = g;
  pen.fillRect(x - 260, RULER, 284, view.h);
  pen.restore();
}
