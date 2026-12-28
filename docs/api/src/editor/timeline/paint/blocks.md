# src/editor/timeline/paint/blocks.ts

Draws one block.

## BlockLook

```ts
export interface BlockLook { picked: boolean; dim: boolean; wave?: readonly number[] }
```

## outline

```ts
export function outline(p: Paint, s: Shape, grips: boolean): void
```

The selection border, with edge grips when wide enough.

## drawDashed

```ts
export function drawDashed(p: Paint, b: Block, s: Shape): void
```

The dashed look of a suggestion or a drop preview.

## drawBlock

```ts
export function drawBlock(p: Paint, v: Live, look: BlockLook): void
```

Draws from the animated values: pop in, shrink out, lift while dragged, fade from dashed to solid. A zoom's fill follows its ramps. An effect starts with its icon (`marks.ts`) and is half as strong while another change-over covers it, with the reason next to its name. An added sound shows its wave (`sound.md`). Camera moves are diamonds. Cuts and speed use `drawPatch`. Clips and trims are drawn by `film.ts`.
