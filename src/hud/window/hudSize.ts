import type { CSSProperties } from "react";

export const CARD = { w: 380, pad: 16, gap: 16, head: 48, hero: 196, row: 52, rows: 4, record: 48 };
export const CARD_H =
  CARD.head + CARD.hero + CARD.gap + CARD.row * CARD.rows + CARD.gap + CARD.record + CARD.pad;

export const PILL_H = 62;
const EDGE = 8;
const GAP = 10;
const BUTTON = 42;
const BUBBLE = 44;
const CLOCK = 6 + 9 + 6 + 52;
const WARN = 20;

export const SHEET_H = CARD.row * 3 + EDGE;
export const SHEET_LIST_H = 304;

export type SheetSize = "shut" | "rows" | "list";
export type HudMode = "idle" | "take";

// What the other parts of the pill leave for the sound wave.
export function meterSize({ cam, warn }: { cam: boolean; warn: boolean }) {
  const parts = CLOCK + (GAP + BUTTON) * 3 + (cam ? BUBBLE + GAP : 0) + (warn ? WARN + GAP : 0);
  return { w: CARD.w - EDGE * 2 - GAP - parts, h: 40 };
}

const SHEETS: Record<SheetSize, number> = { shut: 0, rows: SHEET_H, list: SHEET_LIST_H };

// INVARIANT: every state is as wide as the card. A change of size is then a change of the lower edge
// alone, which nobody can see the window lag behind.
export function hudSize(mode: HudMode, sheet: SheetSize = "shut") {
  return { width: CARD.w, height: mode === "idle" ? CARD_H : PILL_H + SHEETS[sheet] };
}

const px = (n: number) => `${n}px`;

export const SIZE_VARS = {
  "--h-w": px(CARD.w),
  "--h-h": px(CARD_H),
  "--h-pad": px(CARD.pad),
  "--h-gap": px(CARD.gap),
  "--h-head": px(CARD.head),
  "--h-hero": px(CARD.hero),
  "--h-row": px(CARD.row),
  "--h-record": px(CARD.record),
  "--h-pill": px(PILL_H),
  "--h-sheet": px(SHEET_H),
  "--h-sheet-list": px(SHEET_LIST_H),
} as CSSProperties;
