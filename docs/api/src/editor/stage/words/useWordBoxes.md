# src/editor/stage/words/useWordBoxes.ts

Where the free texts of this moment stand on the preview.

## WordBox

```ts
export interface WordBox {
  id: string;
  layer: number;
  w: WholeWords;
  ground: Ground;
  room: Room;
}
```

## groundOf

```ts
export function groundOf(w: WholeWords, frame: MaskFrame, canvasW: number, canvasH: number): Ground
```

The canvas, or the window as the zoom shows it now.

## useWordBoxes

```ts
export function useWordBoxes(
  looks: readonly Look[],
  frame: MaskFrame,
  canvasW: number,
  canvasH: number,
  t: number,
): WordBox[]
```

`free_text_area` measures each text at rest, in the middle and without its turn. Place and turn are added here, so moving a text does not ask again.

### Used by

`Stage`, `thingAt`
