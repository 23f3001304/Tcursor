# src/editor/timeline/quick/mainValue.ts

The one value of a thing that can be stepped up and down.

## MainValue

```ts
export interface MainValue { name: string; text: string; less: EditOp[]; more: EditOp[] }
```

## RATES

```ts
export const RATES: number[]
```

The speed steps.

## ZOOM_RANGE

```ts
export const ZOOM_RANGE: readonly [1.1, 4]
```

## stepIn

```ts
export function stepIn(list: readonly number[], v: number, by: 1 | -1): number
```

The next value in the list beyond `v`, or `v` at the end. A value between two steps goes to the next step in that direction.

## amountOf

```ts
export function amountOf(hit: SelectedClip, dimDefault: number): number | null
```

An effect's strength or darkness, with the default when it has none of its own.

## mainValue

```ts
export function mainValue(hits: readonly SelectedClip[], dimDefault: number): MainValue | null
```

Zoom amount, speed, text size, effect strength or darkness, and the volume of a sound. For a free text it is the size of its letters, and for a graphic the size of all of it. An effect that is `steady` in the catalogue has none, nor one that somebody made without using the strength. The shown text is from the first pick; each pick steps from its own value. `null` for kinds without such a value.

### Behaviours

`mainValue.test.ts`.
