# src/editor/panels/cursor/cursorFeel.ts

The ready made cursor feels and the bounce amount.

## DEFAULT_CURSOR_SETTINGS

```ts
export const DEFAULT_CURSOR_SETTINGS: CursorSettings
```

## Feel

```ts
export type Feel = "natural" | "smooth" | "cinematic";
```

## FEELS

```ts
export const FEELS: Record<Feel, Pick<CursorSettings, "smoothness" | "path_idealize" | "motion_blur" | "tilt">>
```

What each feel sets. Only these four values.

## feelOf

```ts
export function feelOf(s: CursorSettings): Feel | null
```

The feel the settings match, within 0.001 on all four values, or `null` for a custom mix.

## bounceOf

```ts
export const bounceOf: (s: CursorSettings) => number
```

One number for the bounce: the intensity, or 0 when switched off.

## withBounce

```ts
export const withBounce: (s: CursorSettings, v: number) => CursorSettings
```

The reverse. 0 switches the bounce off and keeps the old intensity.
