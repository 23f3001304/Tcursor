# src/editor/inspectors/free/model/motion/steps.ts

The steps and loops of a movement: where they belong, what a card says and what a change becomes.

## Part

```ts
export type Part = "come" | "stay" | "leave";
```

## StepAt

```ts
export interface StepAt {
  step: Step;
  at: number;
}
```

A step and its place in the list of the project.

## Parts

```ts
export type Parts = Record<Part, StepAt[]>;
```

## partsOf

```ts
export function partsOf(w: WholeWords): Parts
```

Sorts the steps into coming in, staying and leaving.

## sayStep

```ts
export function sayStep(w: WholeWords, { step, at }: StepAt, part: Part): string
```

The first step is told by what the text comes from, the others by where they go.

## sayTiming

```ts
export function sayTiming(s: Step, part: Part): string
```

## sayWave

```ts
export const sayWave = (v: Wave): string
```

What a loop does, such as "Swings in the room it takes".

## sayWaveTiming

```ts
export const sayWaveTiming = (v: Wave): string
```

## HIDDEN

```ts
export const HIDDEN: Partial<Pose>
```

Where a first entrance starts out.

## canAdd

```ts
export const canAdd = (w: WholeWords): boolean
```

## addStep

```ts
export function addStep(w: WholeWords, part: Part, atSecs = 0): WordsChange | null
```

`atSecs` is the playhead in the time of the text and only counts while it stays.

## patchStep

```ts
export const patchStep = (w: WholeWords, at: number, patch: Partial<Step>): WordsChange
```

## dropStep

```ts
export function dropStep(w: WholeWords, at: number): WordsChange
```

With the last step of the entrance the start goes too, or the text would jump.

## addWave

```ts
export const addWave = (w: WholeWords): WordsChange | null
```

## patchWave

```ts
export const patchWave = (w: WholeWords, at: number, patch: Partial<Wave>): WordsChange
```

## dropWave

```ts
export const dropWave = (w: WholeWords, at: number): WordsChange
```

### Behaviours

- `keeps what overlaps the entrance in the entrance, and the rest in the time it stays`
- `goes on with the entrance as long as the text has not come to rest`
- `has no entrance when the text begins at rest`
- `tells when, how long, by what, in which order and how it feels`
- `names a loop and a distance`
- `adds a step at the playhead, and an entrance that starts out hidden`
- `stops at the number of steps and loops the engine takes`
- `puts the text back to rest when its last entrance goes`
- `changes one step, and one part of a pose`
