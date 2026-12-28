import type { Live } from "../engine/view/live";
import type { Reel } from "../engine/reel";
import type { Span } from "../model/blocks";
import { TRIM_IN } from "../model/blocks";
import { GAP } from "../model/tracks";
import { outline } from "./blocks";
import { drawPatch } from "./patches";
import { sceneTile } from "./sceneTile";
import { fade, FONT, roundBox, spot, type Paint } from "./pen";

const CELL_H = 64;

function strip(p: Paint, reel: Reel, from: number, to: number, y: number, h: number): void {
  const { pen, view } = p;
  const cell = CELL_H * reel.aspect;
  const zero = view.x(0);
  const first = Math.floor((from - zero) / cell);
  for (let x = zero + first * cell; x < to; x += cell) {
    const img = reel.at((view.t(x + cell / 2) || 0) / p.filmed);
    if (img) pen.drawImage(img, x, y - (CELL_H - h) / 2, cell - 1, CELL_H);
  }
}

function shine({ pen }: Paint, x: number, y: number, w: number, h: number): void {
  pen.fillStyle = fade(pen, y, h, [
    [0, "rgb(255 255 255 / .12)"],
    [0.2, "rgb(255 255 255 / 0)"],
    [0.7, "rgb(0 0 0 / 0)"],
    [1, "rgb(0 0 0 / .26)"],
  ]);
  pen.fillRect(x, y, w, h);
}

function badge({ pen, tones }: Paint, text: string, x: number, y: number): void {
  pen.font = `600 12px ${FONT}`;
  const w = Math.max(18, pen.measureText(text).width + 11);
  pen.fillStyle = tones.patch.cut;
  roundBox(pen, x, y, w, 18, 6);
  pen.fill();
  pen.fillStyle = "#ffffff";
  pen.fillText(text, x + (w - pen.measureText(text).width) / 2, y + 9.5);
}

export interface FilmLook {
  clips: Live[];
  trims: Live[];
  picks: ReadonlySet<string>;
  carried: { id: string; dx: number; over: string | null } | null;
}

export function drawFilm(p: Paint, reel: Reel, look: FilmLook): void {
  const { pen, view, tones } = p;
  const at = spot(p, "film");
  if (!at || at.y > view.h) return;
  const { y, h } = at;
  const pieces: { span: Span; v?: Live }[] = look.clips.length
    ? look.clips.map((v) => ({ span: v, v }))
    : [{ span: { s: 0, e: view.dur } }];

  const piece = (span: Span, dx: number, v?: Live) => {
    const x = view.x(span.s) + dx;
    const w = view.x(span.e) - view.x(span.s) - (v ? 1 : 0);
    if (x + w < 0 || x > view.w) return;
    const r = Math.min(8, h / 2);
    pen.save();
    roundBox(pen, x, y, w, h, r);
    pen.clip();
    pen.fillStyle = tones.lifted;
    pen.fillRect(x, y, w, h);
    pen.translate(dx, 0);
    if (v?.b.scene) sceneTile(p, { x: view.x(span.s), y, w, h });
    else strip(p, reel, Math.max(0, x) - dx, Math.min(view.w, x + w) - dx, y, h);
    pen.translate(-dx, 0);
    shine(p, x, y, w, h);
    if (v && v.glow > 0.01) {
      pen.fillStyle = `rgb(255 255 255 / ${0.1 * v.glow})`;
      pen.fillRect(x, y, w, h);
    }
    pen.restore();
    if (!v) return;
    if (v.b.label && w > 34) badge(p, v.b.label, Math.max(0, x) + 6, y + 6);
    const s = { x, y, w, h, r };
    if (look.picks.has(v.b.id) || look.carried?.over === v.b.id) outline(p, s, look.picks.has(v.b.id));
  };

  for (const q of pieces) {
    if (q.v && look.carried?.id === q.v.b.id) pen.globalAlpha = 0.35;
    piece(q.span, 0, q.v);
    pen.globalAlpha = 1;
  }
  for (const v of look.trims) {
    const w = view.x(v.e) - view.x(v.s);
    const x = view.x(v.s);
    if (w > 1) drawPatch(p, v.b, { x, y, w, h, r: 8 }, v.glow);
    const edge = v.b.id === TRIM_IN ? x + w : x;
    pen.fillStyle = `rgb(255 255 255 / ${0.72 + 0.28 * v.glow})`;
    pen.save();
    pen.shadowColor = `rgb(${tones.shade} / .5)`;
    pen.shadowBlur = 4;
    roundBox(pen, v.b.id === TRIM_IN ? edge + 3 : edge - 6, y + h / 2 - 11, 3, 22, 1.5);
    pen.fill();
    pen.restore();
  }
}

export function drawCarried(p: Paint, reel: Reel, look: FilmLook): void {
  const held = look.carried && look.clips.find((v) => v.b.id === look.carried!.id);
  const at = spot(p, "film");
  if (!held || !at || !look.carried) return;
  const { pen, view, tones } = p;
  const x = view.x(held.s) + look.carried.dx;
  const w = view.x(held.e) - view.x(held.s) - 1;
  const y = at.y - 4;
  pen.save();
  pen.shadowColor = `rgb(${tones.shade} / .6)`;
  pen.shadowBlur = 22;
  pen.shadowOffsetY = 8;
  pen.fillStyle = tones.lifted;
  roundBox(pen, x, y, w, at.h, 8);
  pen.fill();
  pen.restore();
  pen.save();
  roundBox(pen, x, y, w, at.h, 8);
  pen.clip();
  pen.translate(look.carried.dx, 0);
  if (held.b.scene) sceneTile(p, { x: view.x(held.s), y, w, h: at.h });
  else strip(p, reel, x - look.carried.dx, x + w - look.carried.dx, y, at.h);
  pen.restore();
  outline(p, { x, y, w, h: at.h, r: 8 }, false);
}

export function drawClicks(p: Paint, clicks: readonly number[]): void {
  const at = spot(p, "film");
  const { pen, view, tones } = p;
  if (!at || view.scale <= 0.014) return;
  pen.fillStyle = tones.point;
  for (const t of clicks) {
    const x = view.x(t);
    if (x < 0 || x > view.w) continue;
    pen.beginPath();
    pen.arc(x, at.y + at.h + GAP / 2, 1.5, 0, 7);
    pen.fill();
  }
}
