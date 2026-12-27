# src/editor/timeline/paint/marks.ts

The small icon at the start of an effect's block.

## MARK_W

```ts
export const MARK_W = 20;
```

The room the icon takes, with the space after it.

## drawMark

```ts
export function drawMark(p: Paint, mark: Block["mark"], x: number, mid: number): number
```

Draws in the colour that is set on the pen and returns the room it took: 0 for a block without an icon. The paths are made once.
