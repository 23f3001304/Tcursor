# src/editor/stage/words/drag/frameMath.ts

The sums of the frame around a free text.

## Pt

```ts
export type Pt = readonly [x: number, y: number];
```

## Ground

```ts
export interface Ground {
  at: Pt;
  size: Pt;
}
```

## Room

```ts
export interface Room {
  half: Pt;
  size: number;
}
```

Half its width and height, measured at `size`.

## sizeOf

```ts
export const sizeOf = (w: WholeWords): number
```

The size of the letters, or the width of a text that fills its width.

## middleOf

```ts
export const middleOf = (g: Ground, at: Pt): Pt
```

## halfPx

```ts
export const halfPx = (g: Ground, r: Room, size: number): Pt
```

## roundTurn

```ts
export function roundTurn([w, h]: Pt, turn: number): Pt
```

The straight box around a turned one.

## movedAt

```ts
export function movedAt(from: Pt, by: Pt, half: Pt, g: Ground, snap: SnapTol | null)
```

Catches the same lines as the panels: middle, thirds and margins, with the middle or an edge. `snap` is `null` while Alt is held.

## grown

```ts
export const grown = (middle: Pt, from: Pt, to: Pt): number
```

How much further from the middle the pointer is.

## sizedBy

```ts
export function sizedBy(w: WholeWords, k: number, r: Room, g: Ground): WordsChange
```

The words keep their lines: a text that already runs on gets more width with its size, one on a single line gets it when it needs it.

## turnedTo

```ts
export function turnedTo(was: number, middle: Pt, from: Pt, to: Pt, free: boolean): number
```

Whole degrees between -180 and 180. Catches every 45 unless `free`.

## inFrame

```ts
export function inFrame(p: Pt, middle: Pt, half: Pt, turn: number, slack: number): boolean
```

### Behaviours

- `catches the middle of the picture, and shows the line it caught`
- `catches the margin with an edge of the text`
- `goes anywhere without the lines`
- `stands on the window when it lies on the window`
- `grows with the distance from the middle`
- `changes only the size while there is room`
- `asks for more width before a line would break`
- `keeps the breaks of a text that already runs on`
- `knows that letters are larger on a window`
- `changes the width of a text that fills its width`
- `lets the frame grow along before the engine has measured again`
- `follows the pointer around the middle`
- `catches straight and slanted by half, unless it is let free`
- `knows the straight box around it`
- `is pressed inside its turned frame only`
