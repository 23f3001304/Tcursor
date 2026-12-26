# src/editor/timeline/model/quiet.ts

The quiet parts that are safe to cut.

## quietAround

```ts
export function quietAround(spans: readonly [number, number][], clicks: readonly number[]): Span[]
```

Keeps 500ms on each side of a click, because something happens there even in silence. Pieces under 1 second are dropped.

## notCutYet

```ts
export const notCutYet = (quiet: readonly Span[], cuts: readonly { start_ms: number; end_ms: number }[]): Span[]
```

Drops any quiet part that touches a cut.

## lengthOf

```ts
export const lengthOf = (spans: readonly Span[]): number
```

### Behaviours

`quiet.test.ts`.
