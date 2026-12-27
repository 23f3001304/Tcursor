# src/editor/inspectors/parts/behind/ground.ts

The flat colour behind words, wherever it comes from.

## Ground

```ts
export interface Ground { tone: string; much: number; paint: (tone: string) => LookChange; set: (much: number) => LookChange }
```

`much` is how much of it shows, 0 for none. `tone` is kept while there is none, so it comes back in the same colour.

## groundKnob

```ts
export const groundKnob = ({ made }: Look): Knob | undefined
```

The slider called `ground` that some effects have for it.

## paintsGround

```ts
export const paintsGround = (k: Look): boolean
```

Whether the first colour of its effect is the one behind everything else. That colour then has its own control and is left out of the row of colours.

## groundOf

```ts
export function groundOf(k: Look): Ground | null
```

It has three homes: a slider of the effect on the words, the ground under that effect's sheets, or the text's own `behind.tone`. This finds the right one, so the page has one control for all of them.
