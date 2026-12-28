# src/editor/timeline/paint/sound.ts

The wave of an added sound on its block.

## drawSound

```ts
export function drawSound({ pen, view, tones }: Paint, b: Block, s: Shape, wave: readonly number[], said: number): void
```

As loud as it is played, so a quieter sound has a lower wave. Behind its name the wave is faint.
