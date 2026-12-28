# src/shared/made/made.ts

Questions about one effect that somebody made, and small changes to it. All of it is plain data in and out.

## MAX_KNOBS

```ts
export const MAX_KNOBS = 8;
```

## MAX_TONES

```ts
export const MAX_TONES = 6;
```

## MAX_PARTS

```ts
export const MAX_PARTS = 6;
```

## MOST_SHEETS

```ts
export const MOST_SHEETS = 400;
```

## MAX_NAME

```ts
export const MAX_NAME = 40;
```

## MAX_LONG

```ts
export const MAX_LONG = 4000;
```

Letters in one formula. All of these are cut off in Rust too.

## MOST_PAST

```ts
export const MOST_PAST = 3;
```

Seconds an effect can look back.

## MAX_CHOICES

```ts
export const MAX_CHOICES = 8;
```

Names a slider can have instead of numbers.
## MAX_WORD

```ts
export const MAX_WORD = 16;
```

The most characters of the word of an effect.

## lookOf

```ts
export const lookOf = (on: On): string
```

The look of the catalogue it lies on the timeline as.

## onOf

```ts
export const onOf = (look: string): On | undefined
```

## isMade

```ts
export const isMade = (look: string): boolean
```

Whether a look is an effect of its own, which the catalogue only knows by the place it lies on. A text with an effect on it is not one.

## WholeMade

```ts
export type WholeMade = Required<Omit<Made, "like">> & Pick<Made, "like">;
```

## wholeMade

```ts
export function wholeMade(m: MadeChange): WholeMade
```

With everything written down, also what is as usual, so that it takes the place of all that was there.

## isSheets

```ts
export const isSheets = (p: Part): p is { sheets: Sheets }
```

## bodyOf

```ts
export const bodyOf = (p: Part): Pixels | Sheets
```

## withBody

```ts
export const withBody = (p: Part, change: Pixels | Sheets): Part
```

## onWords

```ts
export const onWords = (m: Pick<Made, "parts">): boolean
```

Whether one of its parts works on the letters of a text. Such an effect lies on a free text.

## formulasOf

```ts
export const formulasOf = (m: Pick<Made, "parts">): string[]
```

## usesName

```ts
export function usesName(m: Pick<Made, "parts"> | undefined, ...names: string[]): boolean
```

Whether a formula has one of these as a whole word. A page only shows what the effect listens to.

## usesStrength

```ts
export const usesStrength = (m: Made | undefined): boolean
```

## usesPlace

```ts
export const usesPlace = (m: Made | undefined): boolean
```

## usesStills

```ts
export const usesStills = (m: Made): boolean
```

Whether it shows other moments of the recording, on sheets or with `still`.

## looksBack

```ts
export const looksBack = (m: Made): boolean
```

Whether it shows what was there a moment ago.

## usesTones

```ts
export const usesTones = (m: Made): boolean
```

## knobNow

```ts
export function knobNow(k: Knob, set: Look["set"]): number
```

The value the slider has on this block, in its bounds, or the one it begins with.

## asItIs

```ts
export const asItIs = (m: Made, set: Look["set"]): WholeMade
```

The effect as it is on this block: what its sliders are set to is what they begin with.

## sameMade

```ts
export function sameMade(a: MadeChange, b: MadeChange): boolean
```

Does not mind the order, or whether what is as usual was written down.

## nameOf

```ts
export const nameOf = (k: Pick<Look, "made">): string
```

### Behaviours

- `has the value of a slider that was set, in its bounds, or the one it begins with`
- `says what its formulas need`
- `is the same with and without what is as usual`

## hasGround

```ts
export const hasGround = (m: Pick<Made, "parts">): boolean
```

Whether its sheets lie on a flat colour, which is then the first one of its `tones`.
