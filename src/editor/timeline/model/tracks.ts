import { LAYOUT_NAMES } from "../../model/layoutNames";
import type { Block, TrackId } from "./blocks";

export const RULER = 28;
export const LEAD = 8;
export const GAP = 4;
export const ROW_GAP = 2;

export const TRACK_H: Record<TrackId, number> = {
  film: 64,
  mic: 48,
  system: 36,
  sound: 28,
  voice: 36,
  music: 36,
  zoom: 44,
  caption: 28,
  layout: 28,
  camera: 28,
  effect: 28,
};
const SMALL: Record<TrackId, number> = {
  film: 36,
  mic: 20,
  system: 20,
  sound: 20,
  voice: 20,
  music: 20,
  zoom: 20,
  caption: 20,
  layout: 20,
  camera: 20,
  effect: 20,
};
const [FILM_LEAST, ROW_LEAST] = [24, 18];
const [FULL, READABLE, LEAST] = [2, 1, 0];

export const TRACK_NAMES: Record<TrackId, string> = {
  film: "Recording",
  mic: "Microphone",
  system: "Computer sound",
  sound: "Sounds",
  voice: "Voice",
  music: "Music",
  zoom: "Zoom",
  caption: "Captions",
  layout: "Layout",
  camera: "Camera",
  effect: "Effects",
};

export interface TrackBox {
  id: TrackId;
  y: number;
  h: number;
  rows: number;
  rowH: number;
}

export interface TrackLayout {
  all: TrackBox[];
  tall: number;
}

export interface Has {
  mic: boolean;
  system: boolean;
  webcam: boolean;
}

export interface Fit {
  room: number;
  open: TrackId | null;
}

export function rowsUsed(blocks: readonly Block[], id: TrackId): number {
  return blocks.reduce((n, b) => (b.track === id ? Math.max(n, b.row + 1) : n), 1);
}

const ORDER = [
  ...(["film", "mic", "system", "voice", "sound", "music"] as const),
  ...(["zoom", "caption", "layout", "camera", "effect"] as const),
];
const WHEN_USED: ReadonlySet<TrackId> = new Set(["camera", "voice", "sound", "music"]);
const moved = (b: Block) => b.kind === "layout" && b.label !== LAYOUT_NAMES.screen;

// The tracks of sounds are only there when something lies on them, so what a plan offers counts too.
export const withSounds = (blocks: readonly Block[], hints: readonly Block[]): Block[] => [
  ...blocks,
  ...hints.filter((h) => ["voice", "sound", "music"].includes(h.track)),
];

export function tracksFor(blocks: readonly Block[], has: Has, also: TrackId | null = null): TrackId[] {
  return ORDER.filter((id) => {
    if (id === also) return true;
    if (id === "mic") return has.mic;
    if (id === "system") return has.system;
    if (id === "layout") return has.webcam || blocks.some(moved);
    if (WHEN_USED.has(id)) return blocks.some((b) => b.track === id);
    return true;
  });
}

function sizeAt(id: TrackId, level: number): number {
  const [from, to] =
    level > READABLE ? [SMALL[id], TRACK_H[id]] : [id === "film" ? FILM_LEAST : ROW_LEAST, SMALL[id]];
  return Math.floor(from + (to - from) * (level > READABLE ? level - READABLE : level));
}

export function fitTracks(
  ids: readonly TrackId[],
  blocks: readonly Block[],
  { room, open }: Fit,
): TrackLayout {
  const rowsOf = (id: TrackId) => rowsUsed(blocks, id);
  const rowOf = (id: TrackId, level: number, kept: number) =>
    sizeAt(id, id === open ? Math.max(level, kept) : level);
  const used = (level: number, kept: number) =>
    ids.reduce((y, id) => y + (rowOf(id, level, kept) + ROW_GAP) * rowsOf(id) - ROW_GAP + GAP, GAP);
  const newRow = used(LEAST, LEAST) + ROW_LEAST + ROW_GAP <= room;
  const tall = (level: number, kept: number) =>
    used(level, kept) + (newRow ? rowOf("effect", level, kept) + ROW_GAP : 0);

  const kept = [FULL, READABLE].find((k) => tall(LEAST, k) <= room) ?? LEAST;
  const under = [FULL, READABLE].find((k) => tall(k, kept) <= room) ?? LEAST;
  const [from, to] = [tall(under, kept), tall(Math.min(FULL, under + 1), kept)];
  const level = to > from ? under + Math.max(0, room - from) / (to - from) : under;

  let y = GAP;
  const all = ids.map((id): TrackBox => {
    const rowH = rowOf(id, level, kept);
    const spare = id === "effect" ? Math.floor((room - used(level, kept)) / (rowH + ROW_GAP)) : 0;
    const rows = rowsOf(id) + Math.max(0, spare);
    const h = (rowH + ROW_GAP) * rows - ROW_GAP;
    const box = { id, y, h, rows, rowH };
    y += h + GAP;
    return box;
  });
  return { all, tall: y };
}

export const WHOLE_LINE = { ruler: RULER, slider: 16 };

export function naturalTall(blocks: readonly Block[], has: Has): number {
  const ids = [...tracksFor(blocks, has), "effect" as const];
  const rows = ids.reduce((y, id, i) => {
    const n = i < ids.length - 1 ? rowsUsed(blocks, id) : 1;
    return y + (TRACK_H[id] + ROW_GAP) * n + (i < ids.length - 1 ? GAP - ROW_GAP : 0);
  }, GAP);
  return WHOLE_LINE.ruler + rows + WHOLE_LINE.slider;
}

export function placeOf(tracks: TrackLayout, id: TrackId, row: number): { y: number; h: number } | null {
  const t = tracks.all.find((q) => q.id === id);
  return t ? { y: t.y + row * (t.rowH + ROW_GAP), h: t.rowH } : null;
}

export function rowAt(tracks: TrackLayout, id: TrackId, y: number): number {
  const t = tracks.all.find((q) => q.id === id);
  if (!t) return 0;
  return Math.max(0, Math.min(t.rows - 1, Math.floor((y - t.y) / (t.rowH + ROW_GAP))));
}
