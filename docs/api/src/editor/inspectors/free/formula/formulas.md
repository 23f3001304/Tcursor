# src/editor/inspectors/free/formula/formulas.ts

The places in a free text that take a formula of your own.

## Slot

```ts
export interface Slot {
  key: string;
  label: string;
  says: string;
  names: readonly Said[];
  now: (w: WholeWords) => string;
  put: (w: WholeWords, formula: string) => WordsChange;
}
```

`now` reads the formula, `put` makes the change for a new one, `names` are the names it may use.

## playSlot

```ts
export const playSlot = (at: number, part: PlayPart, label: string, says: string): Slot
```

One value of one set of a movement. The first formula also makes the first set.

## WARP_SLOTS

```ts
export const WARP_SLOTS: readonly Slot[]
```

## LOOK_SLOTS

```ts
export const LOOK_SLOTS: readonly Slot[]
```

The surface and the air around the text.

## playSlots

```ts
export const playSlots = (at: number): Slot[]
```

All values of set `at`.

## markSlots

```ts
export const markSlots = (at: number): Slot[]
```

All values of shape `at`.

## whyNot

```ts
export function whyNot(error: unknown): string
```

The engine's reason as one sentence, without the name of the field.

### Behaviours

- `reads and writes one formula of the look`
- `takes an empty formula out again`
- `changes one set of a movement and keeps the others`
- `begins a first set when there is none`
- `leaves out which field it was, and keeps the reason`
