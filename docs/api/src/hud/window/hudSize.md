# src/hud/window/hudSize.ts

Every size the recorder window depends on, in one place. The styles read the same numbers as `--h-*` variables, so the window and what is in it cannot disagree.

## CARD

```ts
export const CARD: { w: number; pad: number; gap: number; head: number; hero: number; row: number; rows: number; record: number }
```

The parts of the idle card in px. The preview is 16:9 between the card's edges.

## CARD_H

```ts
export const CARD_H: number   // 548
```

The card's height, added up from `CARD`.

## PILL_H

```ts
export const PILL_H: number   // 62
```

The height of the take pill.

## meterSize

```ts
export function meterSize(parts: { cam: boolean; warn: boolean }): { w: number; h: number }
```

The level slot of the pill: what the other parts leave free, 40 high.

## SHEET_H

```ts
export const SHEET_H: number   // 164
```

The Sources sheet with its three rows.

## SHEET_LIST_H

```ts
export const SHEET_LIST_H: number   // 304
```

The Sources sheet with a list in it. Longer lists scroll.

## SheetSize

```ts
export type SheetSize = "shut" | "rows" | "list"
```

How far the sheet is open.

## HudMode

```ts
export type HudMode = "idle" | "take"
```

The card or the pill.

## hudSize

```ts
export function hudSize(mode: HudMode, sheet?: SheetSize): { width: number; height: number }
```

The window's size. Every state is as wide as the card, so a change of size only ever moves the lower edge.
*Why:* Windows draws a new window size and the page in it at different moments. At a side edge that is seen as a
shake; at a lower edge that is transparent at that moment there is nothing to see.

## SIZE_VARS

```ts
export const SIZE_VARS: CSSProperties
```

`CARD` and the heights as CSS variables, set on `.hud`.
