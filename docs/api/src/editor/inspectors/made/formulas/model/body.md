# src/editor/inspectors/made/formulas/model/body.ts

What the fold edits, and every change of it. All of it is plain data in and out.

## Body

```ts
export interface Body { parts: Part[]; knobs: Knob[]; flash?: string }
```

## Slot

```ts
export interface Slot { part: number | "knob" | "flash"; key: string }
```

Where something is written: a formula of a part, the one of the flashes, or the short name of a slider.

## Wrong

```ts
export interface Wrong { at: Slot; why: string }
```

## bodyIn

```ts
export const bodyIn = (m: Pick<Made, "parts" | "knobs" | "flash">): Body
```

## said

```ts
export const said = (b: Body): string
```

For comparing two.

## isAt

```ts
export const isAt = (w: Wrong | null, part: Slot["part"], key: string): boolean
```

## formulaOf

```ts
export const formulaOf = (p: Part, key: FormulaKey): string | undefined
```

## withPart

```ts
export const withPart = (b: Body, at: number, next: Part): Body
```

## withoutPart

```ts
export const withoutPart = (b: Body, at: number): Body
```

## withFormula

```ts
export const withFormula = (b: Body, at: number, key: FormulaKey, text: string | undefined): Body
```

## withKnob

```ts
export const withKnob = (b: Body, at: number, change: Partial<Knob>): Body
```

## asChoice

```ts
export const asChoice = (k: Knob, names: string[]): Partial<Knob>
```

The slider as a choice of these names, counted from 0. With fewer than two names it is a slider again.

## withoutKnob

```ts
export const withoutKnob = (b: Body, at: number): Body
```

## addKnob

```ts
export function addKnob(b: Body): Body
```

## renameKnob

```ts
export function renameKnob(b: Body, at: number, key: string): Body
```

The formulas go on meaning the same slider when its short name changes.

## keyError

```ts
export function keyError(key: string, b: Body, at: number): string
```

Empty when the short name can be used.

## wrongOf

```ts
export function wrongOf(error: unknown, typed: Slot): Wrong
```

The engine says which formula it could not read, which is not always the one that was typed in.

## inLines

```ts
export const inLines = (text: string): string
```

The own steps of a part are kept in one line and shown one below the other.

## inOneLine

```ts
export const inOneLine = (text: string): string
```

## newPart

```ts
export const newPart = (sheets: boolean): Part
```

## nameOfPart

```ts
export const nameOfPart = (p: Part): string
```

### Behaviours

- `writes one, and leaves everything else alone`
- `shows the own steps one below the other, and keeps them in one line`
- `turn into a choice and back`
- `get a short name that is free`
- `take the formulas along when the short name changes, but only the whole word`
- `do not take a name that means something already`
- `goes to the formula it means, not to the one that was typed in`
- `stays with what was typed when it names no formula`
