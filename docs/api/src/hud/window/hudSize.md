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

## METER

```ts
export const METER: { w: number; h: number }
```

The level slot of the pill, 150 by 40.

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

## PillParts

```ts
export interface PillParts { cam: boolean; meter: boolean; warn: boolean }
```

Which optional parts the pill shows.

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

## FULL_PILL

```ts
export const FULL_PILL: PillParts
```

Camera and level, no warning.

## takeWidth

```ts
export function takeWidth(parts: PillParts): number
```

The pill's width for what it shows, 473 with camera and level.

## hudSize

```ts
export function hudSize(mode: HudMode, pill?: PillParts, sheet?: SheetSize): { width: number; height: number }
```

The window's size. The sheet adds height and never width.

## SIZE_VARS

```ts
export const SIZE_VARS: CSSProperties
```

`CARD` and the heights as CSS variables, set on `.hud`.
