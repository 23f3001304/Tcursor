import type { CSSProperties } from "react";

export const CARD = { w: 380, pad: 16, gap: 16, head: 48, hero: 196, row: 52, rows: 4, record: 48 };
export const CARD_H =
  CARD.head + CARD.hero + CARD.gap + CARD.row * CARD.rows + CARD.gap + CARD.record + CARD.pad;

export const PILL_H = 62;
export const METER = { w: 150, h: 40 };
const EDGE = 8;
const GAP = 10;
const BUTTON = 42;
const BUBBLE = 44;
const CLOCK = 6 + 9 + 6 + 52;
const WARN = 20;
const METER_LEAD = 4;
const SAFETY = 10;

export const SHEET_H = CARD.row * 3 + EDGE;
export const SHEET_LIST_H = 304;

export interface PillParts {
  cam: boolean;
  meter: boolean;
  warn: boolean;
}

export type SheetSize = "shut" | "rows" | "list";
export type HudMode = "idle" | "take";

export const FULL_PILL: PillParts = { cam: true, meter: true, warn: false };

export function takeWidth({ cam, meter, warn }: PillParts): number {
  return (
    EDGE * 2 +
    CLOCK +
    (GAP + BUTTON) * 3 +
    SAFETY +
    (cam ? BUBBLE + GAP : 0) +
    (meter ? METER_LEAD + METER.w + GAP : 0) +
    (warn ? WARN + GAP : 0)
  );
}

const SHEETS: Record<SheetSize, number> = { shut: 0, rows: SHEET_H, list: SHEET_LIST_H };

export function hudSize(mode: HudMode, pill: PillParts = FULL_PILL, sheet: SheetSize = "shut") {
  return mode === "idle"
    ? { width: CARD.w, height: CARD_H }
    : { width: takeWidth(pill), height: PILL_H + SHEETS[sheet] };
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
