import type { Live } from "../engine/view/live";
import { leastWide, type Block } from "../model/blocks";
import { drawMark } from "./marks";
import { fade, FONT, roundBox, smooth, spot, writeIn, type Paint } from "./pen";
import { drawPatch } from "./patches";
import { drawSound } from "./sound";
import { toneFor } from "./tones";

export interface BlockLook {
  picked: boolean;
  dim: boolean;
  wave?: readonly number[];
}

export interface Shape {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
}

const RAMP_STEPS = 14;
const COVERED = 0.5;

export function outline({ pen, tones }: Paint, s: Shape, grips: boolean): void {
  pen.strokeStyle = tones.edge;
  pen.lineWidth = 1.5;
  roundBox(pen, s.x + 0.25, s.y + 0.25, s.w - 0.5, s.h - 0.5, s.r);
  pen.stroke();
  if (!grips || s.w <= 24) return;
  pen.fillStyle = tones.edge;
  for (const x of [s.x + 3.5, s.x + s.w - 6]) {
    roundBox(pen, x, s.y + s.h / 2 - 6.5, 2.5, 13, 1.25);
    pen.fill();
  }
}

export function drawDashed(p: Paint, b: Block, s: Shape): void {
  if (b.kind === "clip" || b.kind === "trim") return;
  const { pen, tones } = p;
  const tone = toneFor(tones, b.kind, b.mark);
  pen.save();
  pen.shadowColor = `rgb(${tone.glow} / .55)`;
  pen.shadowBlur = 12;
  pen.setLineDash([4, 3]);
  pen.lineWidth = 1.5;
  pen.strokeStyle = `rgb(${tone.glow})`;
  roundBox(pen, s.x + 0.75, s.y + 0.75, s.w - 1.5, s.h - 1.5, s.r);
  pen.stroke();
  pen.restore();
  pen.fillStyle = `rgb(${tone.glow} / .2)`;
  pen.fill();
  pen.fillStyle = b.kind === "zoom" ? tones.ghost.ink : tone.ink;
  pen.font = `500 12px ${FONT}`;
  if (s.w > 38) writeIn(pen, b.label, s.x + 8, s.y + s.h / 2 + 0.5, s.w - 14);
}

function fillBody({ pen, view, tones }: Paint, b: Block, s: Shape, bright: number): void {
  if (b.kind === "clip" || b.kind === "trim") return;
  const tone = toneFor(tones, b.kind, b.mark);
  const body = fade(pen, s.y, s.h, [
    [0, tone.top],
    [1, tone.low],
  ]);
  const curve = b.kind === "zoom" && s.w > 5;
  pen.fillStyle = curve ? tones.zoomBase : body;
  pen.fillRect(s.x, s.y, s.w, s.h);
  if (curve) {
    const a = Math.min(s.w / 2, b.rampIn * view.scale);
    const z = Math.min(s.w / 2, b.rampOut * view.scale);
    const foot = s.y + s.h;
    pen.beginPath();
    pen.moveTo(s.x, foot);
    for (let i = 0; i <= RAMP_STEPS; i++)
      pen.lineTo(s.x + (a * i) / RAMP_STEPS, foot - s.h * smooth(i / RAMP_STEPS));
    for (let i = RAMP_STEPS; i >= 0; i--)
      pen.lineTo(s.x + s.w - (z * i) / RAMP_STEPS, foot - s.h * smooth(i / RAMP_STEPS));
    pen.closePath();
    pen.fillStyle = body;
    pen.fill();
  }
  if (bright > 0.01) {
    pen.fillStyle = `rgb(${tones.hover} / ${0.13 * bright})`;
    pen.fillRect(s.x, s.y, s.w, s.h);
  }
  pen.fillStyle = `rgb(255 255 255 / ${b.kind === "zoom" ? 0.34 : 0.16})`;
  pen.fillRect(s.x, s.y, s.w, 1);
}

// Where the name ends, or 0 when there is no room for one.
function label(p: Paint, b: Block, s: Shape): number {
  const { pen, view, tones } = p;
  if (b.kind === "clip" || b.kind === "trim" || s.w <= 30 || s.h < 15) return 0;
  const zoom = b.kind === "zoom";
  const mid = s.y + s.h / 2 + 0.5;
  const x = Math.max(s.x, 0) + 9;
  const rest = s.x + s.w - x - 9;
  pen.fillStyle = toneFor(tones, b.kind, b.mark).ink;
  pen.font = `${zoom ? 600 : 460} 12px ${FONT}`;
  if (!zoom) {
    const mark = s.w > 34 ? drawMark(p, b.mark, x, mid) : 0;
    if (rest - mark <= 26) return 0;
    const all = b.hint ? `${b.label} · ${b.hint}` : b.label;
    return x + mark + writeIn(pen, all, x + mark, mid, rest - mark);
  }
  const lead = Math.max(0, Math.min(s.w / 4, b.rampIn * view.scale * 0.5));
  if (rest - lead > 22) pen.fillText(b.label, x + lead, mid);
  if (rest - lead <= 116) return 0;
  pen.font = `460 12px ${FONT}`;
  pen.fillText(b.hint, x + lead + 32, mid);
  return 0;
}

function drawPoint(p: Paint, v: Live, y: number, h: number, picked: boolean): void {
  const { pen, view, tones } = p;
  const tone = tones.block.cam;
  const x = view.x(v.s);
  const r = Math.min(6, h / 2) + v.glow + v.lift;
  pen.save();
  if (picked) {
    pen.shadowColor = `rgb(${tone.glow} / .8)`;
    pen.shadowBlur = 12;
  }
  pen.translate(x, y + h / 2);
  pen.rotate(Math.PI / 4);
  pen.fillStyle = tone.low;
  roundBox(pen, -r, -r, r * 2, r * 2, 2.5);
  pen.fill();
  pen.shadowColor = "transparent";
  if (picked) {
    pen.strokeStyle = tones.edge;
    pen.lineWidth = 1.5;
    pen.stroke();
  }
  pen.restore();
}

export function drawBlock(p: Paint, v: Live, look: BlockLook): void {
  const { pen, view, tones, now } = p;
  const b = v.b;
  const age = now - v.born;
  const at = spot(p, b.track, v.row);
  if (age < 0 || !at || at.y > view.h || at.y + at.h < 0) return;
  const picked = look.picked && !v.gone;
  if (b.kind === "cam") return drawPoint(p, v, at.y, at.h, picked);
  const x = view.x(v.s);
  const wide = view.x(v.e) - x;
  const w = Math.max(leastWide(b), wide - (wide > 4 ? 1 : 0.5));
  if (x + w < -8 || x > view.w + 8) return;

  const pop = age > 640 ? 1 : 1 - Math.exp(-age / 95) * Math.cos(age / 85);
  const leave = v.gone ? Math.max(0, 1 - (now - v.gone) / 180) : 1;
  const h = (at.h - 2) * Math.max(0.05, pop) * (0.55 + 0.45 * leave) + v.lift * 3;
  const y = at.y + at.h / 2 - h / 2 - v.lift;
  const s: Shape = { x, y, w, h, r: w > 14 ? 6 : Math.min(3, w / 2) };

  pen.save();
  pen.globalAlpha = Math.min(1, age / 90) * leave * (look.dim ? 0.32 : 1);
  if (v.solid < 0.98) {
    pen.save();
    pen.globalAlpha *= 1 - v.solid;
    drawDashed(p, b, s);
    pen.restore();
    pen.globalAlpha *= v.solid;
  }
  if (b.kind === "cut" || b.kind === "speed") {
    drawPatch(p, b, s, Math.max(v.glow, picked ? 1 : 0));
    if (picked) outline(p, s, false);
  } else if (b.kind !== "clip" && b.kind !== "trim") {
    if (picked || v.lift > 0.02) {
      const up = v.lift > 0.02;
      pen.save();
      pen.shadowColor = up ? `rgb(${tones.shade} / .6)` : `rgb(${toneFor(tones, b.kind, b.mark).glow} / .6)`;
      pen.shadowBlur = 10 + v.lift * 14;
      pen.shadowOffsetY = v.lift * 7;
      pen.fillStyle = tones.lifted;
      roundBox(pen, x, y, w, h, s.r);
      pen.fill();
      pen.restore();
    }
    roundBox(pen, x, y, w, h, s.r);
    pen.save();
    pen.clip();
    const alpha = pen.globalAlpha;
    if (b.covered) pen.globalAlpha = alpha * COVERED;
    fillBody(p, b, s, Math.max(v.glow, picked ? 1 : 0));
    pen.globalAlpha = alpha;
    const said = label(p, b, s);
    if (look.wave) drawSound(p, b, s, look.wave, said + 4);
    pen.restore();
    if (picked) outline(p, s, true);
  }
  pen.restore();
}
