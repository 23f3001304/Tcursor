# src/editor/controls/fields/useGrip.ts

When the grip at the end of a slider's fill shows. The name and the number are inside the same box, so the grip fades out while it would stand on either of them.

## GripRoom

```ts
export interface GripRoom { wide: number; name: number; value: number }
```

The widths of the box, the name and the number, in px. A slider without a name has 0 for both texts.

## gripShown

```ts
export function gripShown(x: number, room: GripRoom): number
```

The grip's opacity with the end of the fill at `x`. It is 1 between the two texts and again at the very end of the box, past the number.

## useGrip

```ts
export function useGrip(box: RefObject<HTMLElement | null>, at: MotionValue<number>, text: string): MotionValue<number>
```

The opacity as a motion value. `at` is the end of the fill as a share of the box. It measures again when `text` changes, because the number gets wider and narrower, and when the box changes size.

### Behaviours

`useGrip.test.ts`, `Slider.test.tsx`.
