# src/shared/brand/brandWave.ts

What each state of the brand mark does, apart from the component so it can be tested.

## MarkState

```ts
export type MarkState = "idle" | "recording" | "exporting" | "directing";
```

## WAVE_LAMBDA

```ts
export const WAVE_LAMBDA = 88;
```

The width of one period of the wave, in SVG units. Moving by exactly this loops without a jump.

## flowSeconds

```ts
export function flowSeconds(state: MarkState, pct = 0): number
```

Seconds per period. `idle` is 0 (still). `exporting` goes from 3 s at 0% to 0.8 s at 100%, with `pct` kept inside that range. The other states take 2 s.

## dotPulses

```ts
export function dotPulses(state: MarkState): boolean
```

Only while recording.

## dotTint

```ts
export function dotTint(state: MarkState): string | null
```

`var(--e-ai)` while directing, else `null`, which keeps the caller's colour.

### Used by

- `TcursorMark.tsx`.

### Behaviours

- `idle never animates`
- `exporting speeds up from 3s at 0% to 0.8s at 100%`
- `only recording pulses`
- `only directing overrides the dot color`
