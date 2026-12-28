import { clock } from "../../util/clock";
import type { Engine } from "../engine/Engine";
import { boxesOf } from "../engine/view/bounds";
import type { Block } from "../model/blocks";
import { RULER } from "../model/tracks";
import { quickSpot, type Side } from "../quick/quickSpot";

export interface Parts {
  tip: HTMLDivElement | null;
  peek: HTMLDivElement | null;
  quick: HTMLDivElement | null;
  over: HTMLDivElement | null;
  heads: HTMLDivElement | null;
  map: HTMLDivElement | null;
  thumb: HTMLDivElement | null;
  vbar: HTMLDivElement | null;
}
export const NO_PARTS: Parts = {
  tip: null,
  peek: null,
  quick: null,
  over: null,
  heads: null,
  map: null,
  thumb: null,
  vbar: null,
};

const PEEK_W = 160;
const TIP_UP = 34;
const SHORTEST_THUMB = 44;
const SHORTEST_VBAR = 28;
const WORDS_FROM = 20;
const BUTTON_FROM = 22;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
const at = (x: number, y: number) => `translate(${Math.round(x)}px, ${Math.round(y)}px)`;

function placeTip({ tip, view }: Engine, el: HTMLElement): void {
  el.hidden = !tip;
  if (!tip) return;
  if (el.textContent !== tip.text) el.textContent = tip.text;
  const w = el.offsetWidth;
  el.style.transform = at(clamp(tip.x - w / 2, 0, view.w - w), Math.max(0, tip.y - TIP_UP));
}

function placePeek({ pointer, view, reel, state }: Engine, el: HTMLElement): void {
  const { hold, over } = pointer;
  const show = hold?.kind === "seek" && !!over && state.thumbs.length > 0 && over.x < view.x(state.filmed);
  el.classList.toggle("show", show);
  if (!show || !over) return;
  const t = view.time(over.x);
  const face = el.firstElementChild as HTMLElement;
  const picture = `url("${reel.url(t / state.filmed)}")`;
  if (face.style.backgroundImage !== picture) face.style.backgroundImage = picture;
  face.style.aspectRatio = String(reel.aspect);
  el.lastElementChild!.textContent = clock(t);
  el.style.transform = at(clamp(view.x(t) - PEEK_W / 2, 4, view.w - PEEK_W - 4), 0);
}

const inTheWay = (b: Block, picks: ReadonlySet<string>) =>
  b.kind !== "clip" && b.kind !== "trim" && !picks.has(b.id);

function placeQuick(line: Engine, el: HTMLElement): void {
  const { live, tracks, view } = line;
  const { picks } = line.state;
  const pick = line.bounds(picks);
  const bar = el.firstElementChild as HTMLElement | null;
  el.style.visibility = pick && bar ? "visible" : "hidden";
  if (!pick || !bar) return;
  const mine = [...picks].join();
  const was = el.dataset.of === mine ? (el.dataset.side as Side) : null;
  const others = boxesOf((b) => inTheWay(b, picks), live, tracks, view);
  const size = { w: bar.offsetWidth, h: bar.offsetHeight };
  const got = quickSpot(pick, size, others, view, was);
  el.dataset.of = mine;
  el.dataset.side = got.side;
  el.style.transform = at(got.x, got.y);
}

function placeRows({ view, tracks }: Engine, el: HTMLElement): void {
  el.style.transform = `translateY(${-view.y}px)`;
  for (const row of el.children as HTMLCollectionOf<HTMLElement>) {
    const id = row.dataset.track;
    const box = tracks.all.find((t) => t.id === id);
    if (!box) continue;
    row.style.top = `${box.y}px`;
    row.style.height = `${box.id === "effect" ? box.rowH : box.h}px`;
    row.toggleAttribute("data-slim", box.rowH < WORDS_FROM);
    row.toggleAttribute("data-tight", box.rowH < BUTTON_FROM);
  }
}

export function vbarBox(room: number, tall: number, y: number): { h: number; y: number } {
  const h = Math.max(SHORTEST_VBAR, (room / tall) * room);
  return { h, y: clamp(y / Math.max(1, tall - room), 0, 1) * (room - h) };
}

function placeMap({ view }: Engine, map: HTMLElement, thumb: HTMLElement): void {
  map.classList.toggle("show", !view.whole);
  const wide = map.clientWidth;
  const span = view.w / view.scale;
  const len = clamp((span / view.dur) * wide, SHORTEST_THUMB, wide);
  thumb.style.width = `${len}px`;
  thumb.style.left = `${clamp(view.at / Math.max(1, view.dur - span), 0, 1) * (wide - len)}px`;
}

export function placeParts(line: Engine, q: Parts): void {
  const { view } = line;
  if (q.tip) placeTip(line, q.tip);
  if (q.peek) placePeek(line, q.peek);
  if (q.quick) placeQuick(line, q.quick);
  if (q.heads) placeRows(line, q.heads);
  if (q.over) {
    const px = view.x(line.time());
    placeRows(line, q.over);
    q.over.style.setProperty("--hint", `${px > 8 && px < 420 ? Math.round(px) + 16 : 16}px`);
  }
  if (q.map && q.thumb) placeMap(line, q.map, q.thumb);
  if (q.vbar) {
    const tall = view.bottom + view.room;
    const box = vbarBox(view.room, tall, view.y);
    q.vbar.classList.toggle("show", tall > view.room + 1);
    q.vbar.style.height = `${box.h}px`;
    q.vbar.style.top = `${RULER + box.y}px`;
  }
}
