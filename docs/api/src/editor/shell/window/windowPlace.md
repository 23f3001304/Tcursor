# src/editor/shell/window/windowPlace.ts

Pure rules for where the editor window goes. Positions are physical pixels.

## Rect

```ts
export interface Rect { x: number; y: number; w: number; h: number }
```

## Place

```ts
export interface Place extends Rect { full: boolean }
```

What is remembered: the windowed rectangle, and whether the window filled the screen.

## Screen

```ts
export interface Screen extends Rect { scale: number }
```

A monitor's work area.

## LEAST

```ts
export const LEAST = { w: 880, h: 560 }
```

The smallest editor, in logical pixels.

## screenOf

```ts
export function screenOf(r: Rect, screens: readonly Screen[], here: Screen): Screen
```

The screen holding the centre of `r`, else `here`.

## windowed

```ts
export function windowed(s: Screen): Rect
```

A centred window of 84% of the screen.

## inside

```ts
export function inside(r: Rect, s: Screen): Rect
```

`r` moved and sized to fit the screen, and not smaller than `LEAST`.

## fills

```ts
export const fills: (r: Rect, s: Rect) => boolean
```

Same rectangle within 2 px.

## openingRect

```ts
export function openingRect(saved: Place | null, screens: readonly Screen[], here: Screen): Rect
```

## toggled

```ts
export function toggled(now: Rect, saved: Place | null, s: Screen): Rect
```

To the full screen, or back to the saved window. If there is none that differs from full, to `windowed`.

## readPlace

```ts
export function readPlace(): Place | null
```

## keepPlace

```ts
export function keepPlace(now: Rect, s: Screen): void
```

While the window fills the screen, the earlier windowed rectangle is kept, so it can be restored.

### Behaviours

- `fills the screen the first time, and leaves the taskbar free`
- `comes back onto a screen that is there when its own is gone`
- `is never smaller than it can work in, nor bigger than the screen`
- `goes to a centred window when there is no size to go back to`
